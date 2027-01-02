#!/usr/bin/env python3
"""The rules of the mutation run, over generated runs. TEST_LOCK is the path of test-lock's run.py."""
import contextlib
import io
import itertools
import os
import re
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest import mock

from hypothesis import assume, given, settings, strategies as st

import mutants

JUDGE = Path(os.environ["TEST_LOCK"]).resolve()
RUN = {"repo": "owner/name", "base": "b" * 40, "head": "h" * 40, "tested": "t" * 40, "policy": "p"}
REAL_RUN = subprocess.run
MOST = mutants.MACHINES * mutants.SHARE

kinds = st.sampled_from(["changed", "all"])
seeds = st.integers()
results = st.sampled_from(sorted(mutants.OUTCOMES))
FILES = ("people", "ranks", "bullet", "supply")
functions = st.sampled_from(["own", "Battle::move_everyone", "Supply::arrives", "Point::towards"])
changes = st.sampled_from(["replace + with -", "replace < with <=", "delete !", "delete field at"])


@st.composite
def codes(draw, least=0, most=60):
    """Every mutant of some code, in the order in which cargo-mutants lists them."""
    places = draw(st.sets(st.tuples(st.sampled_from(FILES), st.integers(1, 20), st.integers(1, 3), changes),
                          min_size=least, max_size=most))
    return [f"crates/simulation/src/{file}.rs:{line}:{column}: {change} in {draw(functions)}"
            for file, line, column, change in sorted(places)]


def some_of(draw, all_of):
    return draw(st.sets(st.sampled_from(all_of))) if all_of else set()


@st.composite
def runs(draw, least=0):
    """What a run has to go on: the code, the lines that changed, what is known to survive and what was caught
    before."""
    every = draw(codes(least))
    kind = draw(kinds)
    changed = some_of(draw, every) if kind == "changed" else set(every)
    assume(len(changed) >= least)
    named = sorted(mutants.keys(every).values())
    return {"kind": kind, "every": every, "changed": [name for name in every if name in changed],
            "survivors": some_of(draw, named), "once_caught": some_of(draw, named) if kind == "changed" else set(),
            "fields": {name: (line, line + draw(st.integers(0, 4))) for name in every if ": delete field " in name
                       for line in [mutants.line_of(name)[1]]},
            "seed": draw(seeds)}


@contextlib.contextmanager
def a_run(made):
    """A planned run in a folder of its own, and what each of its machines is to test."""
    before = os.getcwd()
    with tempfile.TemporaryDirectory() as place:
        os.chdir(place)
        try:
            Path("Cargo.lock").write_text("locked")
            for file in FILES:
                path = Path(f"crates/simulation/src/{file}.rs")
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text("".join(f"line {number} of {file}\n" for number in range(1, 201)))
            folder = Path("plan")
            folder.mkdir()

            def listed(arguments):
                return made["changed"] if "--in-diff" in arguments else made["every"]

            with contextlib.redirect_stdout(io.StringIO()):
                mutants.plan(folder, made["kind"], made["seed"], RUN, made["survivors"], made["once_caught"], listed,
                             lambda: made["fields"])
            yield folder, mutants.load(folder / mutants.SHARES)["shares"]
        finally:
            os.chdir(before)


def log(status, test="ranks::tests::nobody_jumps"):
    return f"    Starting 2 tests\n        PASS [   0.1s] (1/2) simulation a::b\n        {status} [   0.2s] (2/2) simulation {test}\n"


def record(shares, results_of, slow=()):
    """What the machines leave behind when each mutant of their share ends as given. In the log of the slow ones
    a test ran out of time, which cargo-mutants calls caught."""
    out = Path("results")
    out.mkdir(exist_ok=True)
    for machine, share in enumerate(shares):
        part = out / f"mutants-{machine}"
        (part / "log").mkdir(parents=True, exist_ok=True)
        planned = mutants.load("plan/plan.json")["planned_at"]
        mutants.save(part / "ran.json", {"machine": machine, "started": planned, "ended": mutants.now()})
        outcomes = [{"scenario": "Baseline", "summary": "Success"}]
        for number, name in enumerate(name for name in share if name in results_of):
            (part / f"log/{number}.log").write_text(log("TIMEOUT" if name in slow else "FAIL"))
            outcomes.append({"scenario": {"Mutant": {"name": name}}, "summary": results_of[name],
                             "log_path": f"log/{number}.log"})
        mutants.save(part / "outcomes.json", {"outcomes": outcomes})
    return out


def judged(folder, out):
    """The judge's exit code and summary."""
    def quietly(command, **options):
        return REAL_RUN(command, capture_output=True, **options)

    with mock.patch.object(mutants.subprocess, "run", quietly), contextlib.redirect_stdout(io.StringIO()):
        code = mutants.score(folder, out, JUDGE, RUN)
    return code, mutants.load(folder / "summary.json")


@st.composite
def finished_runs(draw, least=0):
    """A run in which every planned mutant was tested, with what became of each."""
    made = draw(runs(least))
    with a_run(made) as (_, shares):
        names = [name for share in shares for name in share]
    # Either anything became of them, or so many were caught that only one that had to be can fail the run.
    if draw(st.booleans()):
        return made, {name: draw(results) for name in names}
    few = draw(st.lists(st.sampled_from(names), max_size=len(names) // 6)) if names else []
    return made, {**dict.fromkeys(names, "CaughtMutant"), **{name: draw(results) for name in few}}


class Plan(unittest.TestCase):
    @given(runs())
    def test_the_plan_is_what_the_machines_are_given(self, made):
        with a_run(made) as (folder, shares):
            breaks = mutants.load(folder / "plan.json")["breaks"]
        names = [name for share in shares for name in share]
        self.assertEqual(sorted(breaks["ids"]), sorted(names))
        self.assertEqual(len(names), len(set(names)))
        self.assertLessEqual(set(names), set(made["every"]))
        self.assertLessEqual(len(shares), mutants.MACHINES)
        self.assertTrue(all(0 < len(share) <= mutants.SHARE for share in shares))
        self.assertEqual(breaks["may_be_empty"], made["kind"] == "changed" and not names)

    @given(runs(least=1))
    def test_no_machine_gets_two_that_may_survive(self, made):
        for fields in (made["fields"], {}):
            with a_run({**made, "fields": fields}) as (folder, shares):
                must = mutants.load(folder / mutants.SHARES)["must"]
            slow = [sum(name not in must for name in share) for share in shares]
            self.assertLessEqual(max(slow, default=0), 1)
            # A machine that has one gets less of the others, and only as many as it has time for.
            quick = [len(share) - count for share, count in zip(shares, slow)]
            for count, others in zip(slow, quick):
                self.assertLessEqual(count * mutants.A_SAMPLED_ONE_TAKES + others, mutants.SHARE)
        # That it always gets less holds when nothing has to go where another one is, which the last plan shows.
        for (one, its), (other, others) in itertools.permutations(zip(slow, quick), 2):
            self.assertTrue(one <= other or its < others or its == 0)

    @given(runs(least=1))
    def test_what_is_tested_with_others_anyway_has_its_time_as_well(self, made):
        with a_run(made) as (folder, shares):
            must = mutants.load(folder / mutants.SHARES)["must"]
        cost = {name: 1 if name in must else mutants.A_SAMPLED_ONE_TAKES for name in made["every"]}
        beside = {name: {field for field, (first, last) in made["fields"].items()
                         if mutants.line_of(field)[0] == mutants.line_of(name)[0] and first <= mutants.line_of(name)[1] <= last}
                  for name in made["every"]}
        for share in shares:
            tested = {*share, *(field for name in share for field in beside[name])}
            # Nothing can share the time of one that takes it all with what it brings.
            self.assertTrue(sum(cost[name] for name in tested) <= mutants.SHARE or len(share) == 1)

    @given(codes(least=1, most=6), st.data())
    def test_every_machine_gets_something_and_every_mutant_one_machine(self, every, data):
        fields = {name: (1, 20) for name in every if ": delete field " in name}
        names, slow = some_of(data.draw, every), some_of(data.draw, every)
        shares = mutants.share_out(names, slow.__contains__, fields)
        self.assertTrue(all(shares))
        self.assertEqual(sorted(name for share in shares for name in share), sorted(names))

    @given(runs(least=1))
    def test_everything_critical_or_once_caught_has_to_be_caught_unless_it_is_known_to_survive(self, made):
        with a_run(made) as (folder, shares):
            must = set(mutants.load(folder / mutants.SHARES)["must"])
        tested = {name for share in shares for name in share}
        key = mutants.keys(made["every"])
        critical = {name for name in made["changed"] if mutants.CRITICAL.search(name)}
        caught = {name for name in made["every"] if key[name] in made["once_caught"]}
        self.assertEqual(must, {name for name in critical | caught if key[name] not in made["survivors"]})
        self.assertLessEqual(must, tested)
        self.assertFalse({key[name] for name in tested} & made["survivors"])

    @given(st.sets(st.sampled_from(mutants.CRITICAL_FUNCTIONS)), st.sampled_from(("replace {} with ()", "delete ! in {}")))
    def test_a_critical_function_that_was_renamed_is_noticed(self, renamed, mutant):
        names = {function: function.replace(r"\w+", "one").replace("?", "") for function in mutants.CRITICAL_FUNCTIONS}
        every = [f"crates/simulation/src/x.rs:1:1: {mutant.format('Its' + name if function in renamed else name)}"
                 for function, name in names.items()]
        self.assertEqual(set(mutants.without_mutants(every)), renamed)
        self.assertEqual({name for name in every if not mutants.CRITICAL.search(name)},
                         {name for name, function in zip(every, names) if function in renamed})

    @given(st.integers(0, 2 * MOST), st.integers(0, 2 * MOST), st.integers(0, 2 * MOST), kinds, seeds)
    def test_a_run_never_leaves_out_what_it_has_no_machines_for_without_saying_so(self, critical, others, known, kind, seed):
        every = [f"crates/simulation/src/{file}.rs:{line}:1: delete ! in own"
                 for file, count in (("ranks", critical), ("supply", others)) for line in range(count)]
        key = mutants.keys(every)
        survivors = {key[name] for name in every[:critical][:known]}
        if critical - len(survivors) > MOST:
            with self.assertRaises(SystemExit):
                mutants.choose(every, every, kind, survivors, set(), seed)
            return
        names, must = mutants.choose(every, every, kind, survivors, set(), seed)
        self.assertEqual(len(must), critical - len(survivors))
        # Each of the sample may survive, and takes the room of several then.
        sample, each = len(names) - len(must), mutants.A_SAMPLED_ONE_TAKES
        self.assertLessEqual(len(must) + each * sample, MOST)
        most = mutants.MACHINES_FOR_A_SAMPLE if kind == "changed" else mutants.MACHINES
        self.assertLessEqual(sample, min(others, most))
        self.assertTrue(sample in (others, most) or len(must) + each * sample > MOST - each)

    @given(codes(), st.integers(1, 500))
    def test_a_mutant_keeps_its_key_when_its_lines_move(self, every, by):
        moved = [re.sub(r":(\d+):", lambda line: f":{int(line[1]) + by}:", name, count=1) for name in every]
        keys = mutants.keys(every)
        self.assertEqual(len(set(keys.values())), len(every))
        self.assertEqual([mutants.keys(moved)[name] for name in moved], [keys[name] for name in every])

    @given(runs(least=1), st.integers(0, 255), st.data())
    def test_a_machine_tests_its_share_and_only_a_broken_run_stops_it(self, made, code, data):
        ran = []

        def cargo(command, **_):
            ran.append(command)
            return subprocess.CompletedProcess(command, code)

        with a_run(made) as (folder, shares):
            assume(shares)
            machine = data.draw(st.integers(0, len(shares) - 1))
            with mock.patch.object(mutants.subprocess, "run", cargo):
                left = mutants.run(folder, machine, Path("out"))
            diff = (folder / "share.diff").read_text()
        chosen = [part.removeprefix("--re=") for part in ran[0] if part.startswith("--re=")]
        tested = {name for name in made["every"] if any(re.search(one, name) for one in chosen)}
        self.assertEqual(tested, set(shares[machine]))
        # The diff has the line of each of them, as it is in the code.
        lines = set(re.findall(r"^\+line (\d+) of (\w+)$", diff, re.MULTILINE))
        self.assertEqual(lines, {re.search(r"(\w+)\.rs:(\d+)", name).group(2, 1) for name in tested})
        self.assertEqual(ran[0][0], "timeout")
        self.assertLess(int(ran[0][3]), 5 * 60)
        self.assertEqual(left == 0, code in mutants.JUDGED_LATER)


class ChangedTests(unittest.TestCase):
    """A test counts as changed when anything it is made of does, and only then."""
    KILLERS = {
        "simulation supply::tests::one": ("src/supply.rs", "#[cfg(test)]\nmod tests {"),
        "simulation expected::list::tests::one": ("src/expected/list.rs", "#[cfg(test)]\npub(crate) mod tests {"),
        "simulation ranks::tests::one": ("src/ranks/tests.rs", ""),
        "simulation monitored::one": ("src/monitored.rs", ""),
        "simulation::sector one": ("tests/sector.rs", ""),
    }
    words = st.text("abc \n", max_size=8)

    @given(st.sampled_from(sorted(KILLERS)), words, words, words, words)
    def test_a_test_is_changed_with_its_own_code_and_not_with_other_code(self, test, code, other_code, body, other_body):
        path, begins = self.KILLERS[test]

        def files(code, body):
            return {f"crates/simulation/{path}": (code + "\n" if begins else "") + begins + body,
                    "crates/simulation/src/elsewhere.rs": code}

        before = files(code, body)
        changed = mutants.changed_tests({test}, before, files(other_code, other_body), "")
        self.assertEqual(changed == {test}, body != other_body)
        self.assertEqual(mutants.changed_tests({test}, before, {}, ""), {test} if begins + body else set())

    PARENTS = {"simulation ranks::tests::one": "src/ranks.rs", "simulation monitored::one": "src/lib.rs"}

    @given(st.sampled_from(sorted(PARENTS)), st.lists(st.sampled_from(["#[cfg(test)]\n", "#[cfg(any())]\n", "#[ignore]\n"])),
           st.lists(st.sampled_from(["#[cfg(test)]\n", "#[cfg(any())]\n", "#[ignore]\n"])), words, words, st.booleans())
    def test_a_test_is_changed_when_its_module_is_declared_in_another_way(self, test, attributes, others, code, other_code, stays):
        name = test.partition(" ")[2].split("::")[-2]

        def files(code, declaration):
            return {f"crates/simulation/{self.PARENTS[test]}": f"{code}\n{declaration}mod other;\n"}

        before = files(code, f"{''.join(attributes)}mod {name};\n")
        after = files(other_code, f"{''.join(others)}mod {name};\n" if stays else "")
        found = mutants.changed_tests({test}, before, after, "")
        self.assertEqual(found == {test}, not stays or attributes != others)

    # What the test calls, where that is, and how it is written there.
    HELPERS = {
        "helps": ("src/ranks.rs", "impl Man {{\n    #[cfg(test)]\n    fn helps() {{\n        {}\n    }}\n}}\n"),
        "HELP": ("src/day.rs", "#[cfg(test)]\npub(crate) const HELP: &str = \"{}\";\n"),
        "crate::aim::tests::alone": ("src/aim.rs", "#[cfg(test)]\npub(crate) mod tests {{\n    pub(crate) fn alone() {{\n        {}\n    }}\n}}\n"),
    }

    @given(st.sampled_from(sorted(HELPERS)), st.sampled_from(["directly", "through another", "not at all"]),
           st.sampled_from("ab"), st.sampled_from("ab"), st.sampled_from("ab"), st.sampled_from("ab"))
    def test_a_test_is_changed_with_the_helpers_that_it_uses(self, name, uses, body, other_body, code, other_code):
        path, written = self.HELPERS[name]
        calls = {"directly": name, "through another": "between", "not at all": "nothing"}[uses]

        def files(body, code):
            return {f"crates/simulation/{path}": f"fn game() {{\n    {code}\n}}\n\n{written.format(body)}",
                    "crates/simulation/src/between.rs": f"#[cfg(test)]\nfn between() {{\n    {name}();\n}}\n",
                    "crates/simulation/src/supply.rs": f"#[cfg(test)]\nmod tests {{\n    {calls};\n}}\n"}

        test = "simulation supply::tests::one"
        found = mutants.changed_tests({test}, files(body, code), files(other_body, other_code), "")
        self.assertEqual(found == {test}, body != other_body and uses != "not at all")

    @given(st.sets(st.sampled_from(FILES)), st.sets(st.sampled_from(FILES)))
    def test_a_mutant_that_a_test_has_caught_is_never_excused(self, excused, caught):
        with tempfile.TemporaryDirectory() as folder:
            survivors = Path(folder) / "survivors.txt"
            survivors.write_text("\n".join(["# Why these survive.", "", *excused]))
            with mock.patch.object(mutants, "SURVIVORS", survivors):
                self.assertEqual(mutants.known_survivors(dict.fromkeys(caught, "a test")), excused - caught)

    @given(st.sampled_from(sorted(KILLERS)), st.sampled_from(sorted(KILLERS)))
    def test_a_test_that_the_settings_begin_to_leave_out_is_changed(self, test, left_out):
        settings = f"+    test(={left_out.partition(' ')[2]}) |"
        found = mutants.changed_tests({test}, {}, {}, settings)
        self.assertEqual(found == {test}, test.partition(" ")[2] == left_out.partition(" ")[2])

    @given(st.sets(st.sampled_from(sorted(KILLERS))), st.sampled_from(["test(/^ranks::/) |", "binary(front) |",
           "test(=ranks::one) | test(~two)", "fail-fast = false", 'slow-timeout = "1s"']), st.booleans())
    def test_settings_that_do_more_than_name_a_test_change_every_test(self, tests, line, is_comment):
        settings = f"+    {'# ' * is_comment}{line}"
        found = mutants.changed_tests(tests, {}, {}, settings)
        self.assertEqual(found, set() if is_comment else tests)


class Score(unittest.TestCase):
    @settings(max_examples=60, deadline=None)
    @given(st.one_of(finished_runs(), finished_runs(least=12)))
    def test_a_finished_run_passes_only_when_enough_was_caught_and_all_that_had_to_be(self, made):
        plan, outcome = made
        with a_run(plan) as (folder, shares):
            code, summary = judged(folder, record(shares, outcome))
            must = mutants.load(folder / mutants.SHARES)["must"]
        counted = [result for result in outcome.values() if result != "Unviable"]
        if not outcome and plan["kind"] == "changed":
            wanted = "N/A"
        elif not counted:
            wanted = "INCOMPLETE"
        elif counted.count("CaughtMutant") / len(counted) < mutants.GOAL:
            wanted = "FAIL"
        else:
            wanted = "PASS"
        self.assertEqual(summary["verdict"], wanted)
        escaped = any(outcome[name] in ("MissedMutant", "Timeout") for name in must)
        nothing_compiles = wanted == "INCOMPLETE" and plan["kind"] == "changed"
        self.assertEqual(code == 0, nothing_compiles or wanted in ("PASS", "N/A") and not escaped)
        if summary.get("strict_score") is not None:
            self.assertEqual(summary["break_timeout"], list(outcome.values()).count("Timeout"))
            self.assertEqual(summary["break_build_error"], list(outcome.values()).count("Unviable"))

    @settings(max_examples=60, deadline=None)
    @given(runs(least=1), st.integers(0, 3))
    def test_a_run_without_a_mutant_that_compiles_passes_only_if_it_tested_all_changed_lines(self, made, machines):
        with mock.patch.object(mutants, "MACHINES_FOR_A_SAMPLE", machines), a_run(made) as (folder, shares):
            tested = {name for share in shares for name in share}
            assume(tested)
            code, _ = judged(folder, record(shares, dict.fromkeys(tested, "Unviable")))
        key = mutants.keys(made["every"])
        unknown = {name for name in made["changed"] if key[name] not in made["survivors"]}
        self.assertEqual(code == 0, made["kind"] == "changed" and unknown <= tested)

    @settings(max_examples=60, deadline=None)
    @given(finished_runs(least=1), st.data())
    def test_a_run_that_was_cut_off_anywhere_never_passes(self, made, data):
        plan, outcome = made
        assume(outcome)
        outcome = dict.fromkeys(outcome, "CaughtMutant")
        with a_run(plan) as (folder, shares):
            lost = data.draw(st.sets(st.sampled_from(sorted(outcome)), min_size=1))
            out = record(shares, {name: result for name, result in outcome.items() if name not in lost})
            # A machine that was cut off before its first result may leave nothing at all.
            for machine, share in enumerate(shares):
                if set(share) <= lost and data.draw(st.booleans()):
                    (out / f"mutants-{machine}" / "outcomes.json").unlink()
            code, summary = judged(folder, out)
        self.assertNotEqual(code, 0)
        self.assertEqual(summary["verdict"], "INCOMPLETE")
        self.assertEqual({p["id"] for p in summary["problems"] if p["kind"] == "missing break"}, lost)

    @settings(max_examples=30, deadline=None)
    @given(finished_runs(least=12), st.data())
    def test_a_field_that_other_machines_delete_as_well_counts_once(self, made, data):
        plan, outcome = made
        fields = [name for name in plan["every"] if ": delete field " in name]
        assume(fields and outcome)
        seen = {}
        for repeats in (False, True):
            with a_run(plan) as (folder, shares):
                out = record(shares, outcome)
                machine = data.draw(st.integers(0, len(shares) - 1))
                again = [name for name in fields if name not in shares[machine]] if repeats else []
                path = out / f"mutants-{machine}" / "outcomes.json"
                more = [{"scenario": {"Mutant": {"name": name}}, "summary": data.draw(results), "log_path": "log/more.log"}
                        for name in again]
                (path.parent / "log/more.log").write_text(log("FAIL"))
                mutants.save(path, {"outcomes": mutants.load(path)["outcomes"] + more})
                code, summary = judged(folder, out)
                seen[repeats] = code, summary["verdict"], summary.get("strict_score"), mutants.load(mutants.CAUGHT_BY)
        self.assertEqual(seen[True], seen[False])

    @settings(max_examples=30, deadline=None)
    @given(finished_runs(least=1))
    def test_a_result_that_was_not_planned_is_refused(self, made):
        plan, outcome = made
        assume(outcome)
        with a_run(plan) as (folder, shares):
            extra = [[*shares[0], "another mutant"], *shares[1:]]
            code, summary = judged(folder, record(extra, {**outcome, "another mutant": "CaughtMutant"}))
        self.assertNotEqual(code, 0)
        self.assertEqual(summary["verdict"], "INCOMPLETE")

    @settings(max_examples=30, deadline=None)
    @given(finished_runs(least=1), st.data())
    def test_running_out_of_time_never_counts_as_caught(self, made, data):
        plan, outcome = made
        caught = sorted(name for name, result in outcome.items() if result == "CaughtMutant")
        assume(caught)
        slow = data.draw(st.sets(st.sampled_from(caught), min_size=1))
        by_the_tool, by_a_test = {**outcome, **dict.fromkeys(slow, "Timeout")}, outcome
        scores = []
        for became, slow_tests in ((outcome, ()), (by_the_tool, ()), (by_a_test, slow)):
            with a_run(plan) as (folder, shares):
                scores.append(judged(folder, record(shares, became, slow_tests))[1]["strict_score"])
                recorded = set(mutants.load(mutants.CAUGHT_BY))
                keys = mutants.load(folder / mutants.SHARES)["keys"]
        self.assertLess(scores[1], scores[0])
        self.assertEqual(scores[2], scores[1])
        self.assertEqual(recorded, {keys[name] for name in caught if name not in slow})


if __name__ == "__main__":
    unittest.main()
