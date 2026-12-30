#!/usr/bin/env python3
"""The rules of the mutation run, over generated runs. TEST_LOCK is the path of test-lock's run.py."""
import contextlib
import io
import os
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

kinds = st.sampled_from(["changed", "half", "all"])
counts = st.integers(0, 60)
machine_counts = st.integers(1, 20)
seeds = st.integers()
results = st.sampled_from(sorted(mutants.OUTCOMES))


def lister(count):
    """Stands in for cargo-mutants: this many mutants, cut into shards as it cuts them."""
    names = [f"mutant {number}" for number in range(count)]

    def listed(arguments):
        if "--shard" not in arguments:
            return list(names)
        shard, shards = map(int, arguments[arguments.index("--shard") + 1].split("/"))
        return names[shard::shards]

    return listed


@contextlib.contextmanager
def a_run(kind, count, machines, seed):
    """A planned run in a folder of its own, and what each of its machines is to test."""
    before = os.getcwd()
    with tempfile.TemporaryDirectory() as place:
        os.chdir(place)
        try:
            Path("Cargo.lock").write_text("locked")
            folder = Path("plan")
            folder.mkdir()
            with contextlib.redirect_stdout(io.StringIO()):
                mutants.plan(folder, kind, machines, seed, RUN, ["--package", "simulation"], lister(count))
            share = mutants.load(folder / "shares.json")
            shares = [lister(count)(mutants.sharded([], shard, share["shards"])) for shard in share["taken"]]
            yield folder, shares
        finally:
            os.chdir(before)


def record(shares, results_of):
    """What the machines leave behind when each mutant of their share ends as given."""
    out = Path("results")
    out.mkdir(exist_ok=True)
    for machine, share in enumerate(shares):
        part = out / f"mutants-{machine}"
        part.mkdir(exist_ok=True)
        planned = mutants.load("plan/plan.json")["planned_at"]
        mutants.save(part / "ran.json", {"started": planned, "ended": mutants.now()})
        outcomes = [{"scenario": "Baseline", "summary": "Success"}]
        outcomes += [{"scenario": {"Mutant": {"name": name}}, "summary": results_of[name]}
                     for name in share if name in results_of]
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
    kind, count = draw(kinds), draw(st.integers(least, 60))
    machines, seed = draw(machine_counts), draw(seeds)
    with a_run(kind, count, machines, seed) as (_, shares):
        names = [name for share in shares for name in share]
    mostly_caught = st.one_of(st.just("CaughtMutant"), st.just("CaughtMutant"), st.just("CaughtMutant"), results)
    each = draw(st.lists(draw(st.sampled_from([results, mostly_caught])), min_size=len(names), max_size=len(names)))
    return (kind, count, machines, seed), dict(zip(names, each))


class Plan(unittest.TestCase):
    @given(kinds, counts, machine_counts, seeds)
    def test_the_plan_is_what_the_machines_are_given(self, kind, count, machines, seed):
        with a_run(kind, count, machines, seed) as (folder, shares):
            breaks = mutants.load(folder / "plan.json")["breaks"]
            names = [name for share in shares for name in share]
            self.assertEqual(sorted(breaks["ids"]), sorted(names))
            self.assertEqual(len(names), len(set(names)))
            self.assertLessEqual(len(shares), machines)
            self.assertEqual(breaks["may_be_empty"], kind == "changed" and count == 0)
            self.assertEqual(bool(names), count > 0)
            if kind == "changed":
                self.assertTrue(all(len(share) <= mutants.SAMPLE for share in shares))
            if kind == "all":
                self.assertEqual(len(names), count)
            if kind == "half":
                self.assertLessEqual(abs(len(names) - count / 2), machines)

    @given(kinds, counts, machine_counts, seeds, st.integers(0, 20), st.integers(0, 255))
    def test_a_machine_tests_its_share_and_only_a_broken_run_stops_it(self, kind, count, machines, seed,
                                                                      machine, code):
        with a_run(kind, count, machines, seed) as (folder, shares):
            ran = []

            def cargo(command, **_):
                ran.append(command)
                return subprocess.CompletedProcess(command, code)

            with mock.patch.object(mutants.subprocess, "run", cargo), contextlib.redirect_stdout(io.StringIO()):
                left = mutants.run(folder, machine, Path("out"))
            if machine >= len(shares):
                self.assertEqual((left, ran), (0, []))
                return
            self.assertEqual(lister(count)(ran[0]), shares[machine])
            self.assertEqual(ran[0][0] == "timeout", kind == "changed")
            self.assertEqual(left == 0, code in mutants.JUDGED_LATER)


class Score(unittest.TestCase):
    @settings(max_examples=60, deadline=None)
    @given(finished_runs())
    def test_a_finished_run_passes_only_when_enough_of_what_counts_was_caught(self, made):
        (kind, count, machines, seed), outcome = made
        with a_run(kind, count, machines, seed) as (folder, shares):
            code, summary = judged(folder, record(shares, outcome))
        counted = [result for result in outcome.values() if result != "Unviable"]
        if count == 0 and kind == "changed":
            wanted = "N/A"
        elif not counted:
            wanted = "INCOMPLETE"
        elif counted.count("CaughtMutant") / len(counted) < mutants.GOAL:
            wanted = "FAIL"
        else:
            wanted = "PASS"
        self.assertEqual(summary["verdict"], wanted)
        self.assertEqual(code == 0, wanted in ("PASS", "N/A"))
        if summary.get("strict_score") is not None:
            self.assertEqual(summary["break_timeout"], list(outcome.values()).count("Timeout"))
            self.assertEqual(summary["break_build_error"], list(outcome.values()).count("Unviable"))

    @settings(max_examples=60, deadline=None)
    @given(finished_runs(least=1), st.data())
    def test_a_run_that_was_cut_off_anywhere_never_passes(self, made, data):
        (kind, count, machines, seed), outcome = made
        outcome = dict.fromkeys(outcome, "CaughtMutant")
        with a_run(kind, count, machines, seed) as (folder, shares):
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
    @given(finished_runs(least=1))
    def test_a_result_that_was_not_planned_is_refused(self, made):
        (kind, count, machines, seed), outcome = made
        with a_run(kind, count, machines, seed) as (folder, shares):
            extra = [[*shares[0], "another mutant"], *shares[1:]]
            code, summary = judged(folder, record(extra, {**outcome, "another mutant": "CaughtMutant"}))
        self.assertNotEqual(code, 0)
        self.assertEqual(summary["verdict"], "INCOMPLETE")

    @settings(max_examples=30, deadline=None)
    @given(finished_runs(least=1), st.data())
    def test_running_out_of_time_never_counts_as_caught(self, made, data):
        (kind, count, machines, seed), outcome = made
        caught = sorted(name for name, result in outcome.items() if result == "CaughtMutant")
        assume(caught)
        slow = data.draw(st.sets(st.sampled_from(caught), min_size=1))
        scores = []
        for became in (outcome, {**outcome, **dict.fromkeys(slow, "Timeout")}):
            with a_run(kind, count, machines, seed) as (folder, shares):
                scores.append(judged(folder, record(shares, became))[1]["strict_score"])
        self.assertLess(scores[1], scores[0])


if __name__ == "__main__":
    unittest.main()
