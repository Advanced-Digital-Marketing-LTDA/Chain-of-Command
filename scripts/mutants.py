#!/usr/bin/env python3
"""The mutation run, in three steps that each run in their own job.

plan   writes down which mutants are going to be tested, before any of them is
run    tests the share of one machine
score  judges what the machines recorded against the plan, in test-lock's proof format

MUTANTS says which run this is:
  changed  for a pull request: a random sample of the mutants on the lines that it changes
  all      every critical mutant, and a random sample of the others
Some mutants have to be caught, whatever the score is:
  - the critical ones: whatever moves people, names them, or takes them away
  - in a pull request, those that a test caught in the last nightly run, if that test is changed or gone
Those in SURVIVORS are known to survive and don't have to.
"""
import argparse
import hashlib
import json
import os
import random
import re
import subprocess
import sys
from collections import Counter
from datetime import datetime, timezone
from pathlib import Path

GOAL = 0.8
# How many mutants one machine has time for, and when it stops.
SHARE = 4
SECONDS = 225
# A mutant of the sample may survive. Then all tests run, which takes the time of this many others.
A_SAMPLED_ONE_TAKES = 3
# GitHub starts at most 256 jobs from one list. A pull request takes at most this many mutants as its sample,
# each on a machine of its own.
MACHINES = 256
MACHINES_FOR_A_SAMPLE = 16
# What moves people, names them, or takes them away: all of these files, and these functions of others.
CRITICAL_FILES = r"^crates/simulation/src/(people|ranks|footwork)\.rs:"
CRITICAL_FUNCTIONS = (
    *(f"Battle::{name}" for name in (
        "move_everyone", "names", "has_gone_on", "loses_one_who_left", "man_joins", "a_band_moves", "is_left_alone",
        "settle_wave", "drive_tanks")),
    "Fighter::move_towards", "Fighter::drawn_at", "Tank::drawn_at", "Tank::leaves", "Spot::between", "Site::point",
    "Site::spot", "Point::towards", r"TheDead::\w+",
    *(f"Front::{name}" for name in (
        r"leaves?_\w+", "neighbour_is_over", "bands_lose_their_fallen", "band_goes_back", "replaces_the_fallen",
        "wrecks", "others_dead")),
    "Sector::wrecks", "Sector::dead", "Sector::dead_mut",
)
IN = r"( in | replace )"
CRITICAL = re.compile(rf"{CRITICAL_FILES}|{IN}({'|'.join(CRITICAL_FUNCTIONS)})\b")
SURVIVORS = Path(".cargo/known-survivors.txt")
# What cargo-mutants calls each result, and what the proof format calls it.
OUTCOMES = {"CaughtMutant": "caught", "MissedMutant": "survived", "Timeout": "timeout", "Unviable": "build_error"}
# 2 means some mutants survived, 3 that some ran out of time and 124 that this machine did. The score judges
# what was recorded.
JUDGED_LATER = (0, 2, 3, 124)
# Where the steps find each other's work, and test-lock's judge.
PLAN = Path("plan")
SHARES = "shares.json"
RESULTS = Path("results")
JUDGE = Path("test-lock/plugins/test-lock/run.py")
# Which test caught each mutant of the last nightly run, by the mutant's key.
CAUGHT_BY = Path("caught-by.json")
TEST_SETTINGS = ".config/nextest.toml"
TESTS_BEGIN = re.compile(r"^#\[cfg\(test\)\]\n(?:pub(?:\(.*\))? )?mod tests \{", re.MULTILINE)
ONLY_FOR_TESTS = re.compile(
    r"^( *)#\[cfg\(test\)\]\n(?:\1#\[.*\]\n)*\1(?!(?:pub(?:\(.*?\))? )?mod )(?:[^\n]*;$|(?s:.*?)\n\1[\])}]+;?$)", re.MULTILINE)
NAMES_A_TEST = re.compile(r"test\(=[\w:]+\)( \|)?")


def now():
    return datetime.now(timezone.utc).isoformat()


def load(path):
    return json.loads(Path(path).read_text())


def save(path, record):
    Path(path).write_text(json.dumps(record, indent=2) + "\n")


def git(*arguments):
    return subprocess.run(["git", *arguments], check=True, capture_output=True, text=True).stdout


def identity(kind):
    """Which run this is. A pull request is tested as the merge of its head into its base."""
    base, head = ("HEAD^1", "HEAD^2") if kind == "changed" else ("HEAD", "HEAD")
    rules = [Path(__file__), Path(".cargo/mutants.toml"), SURVIVORS]
    policy = hashlib.sha256(b"".join(path.read_bytes() for path in rules))
    return {"repo": os.environ["GITHUB_REPOSITORY"], "base": git("rev-parse", base).strip(),
            "head": git("rev-parse", head).strip(), "tested": git("rev-parse", "HEAD").strip(),
            "policy": policy.hexdigest()}


def listed(arguments):
    """The names of the mutants that cargo-mutants would test. It prints nothing at all when there are none."""
    found = subprocess.run(["cargo", "mutants", "--package", "simulation", "--list", "--json", *arguments],
                           check=True, stdout=subprocess.PIPE, text=True).stdout
    return [mutant["name"] for mutant in json.loads(found)] if found.strip() else []


def fields():
    """The first and last line of each mutant that deletes a field."""
    found = subprocess.run(["cargo", "mutants", "--package", "simulation", "--list", "--json"],
                           check=True, stdout=subprocess.PIPE, text=True).stdout
    return {mutant["name"]: (mutant["span"]["start"]["line"], mutant["span"]["end"]["line"])
            for mutant in json.loads(found) if ": delete field " in mutant["name"]}


def line_of(name):
    path, line = name.split(":")[:2]
    return path, int(line)


def tested_with(names, fields):
    """Which mutants are tested as well whenever one of these is. cargo-mutants tests each that deletes a field on
    a line of the others, whatever it is told."""
    at = [(line_of(field)[0], lines, field) for field, lines in fields.items()]
    return {name: {field for path, (first, last), field in at if path == line_of(name)[0] and first <= line_of(name)[1] <= last}
            for name in names}


def without_mutants(every):
    """The critical functions that none of these mutants is in, because someone renamed or removed them."""
    return [name for name in CRITICAL_FUNCTIONS if not any(re.search(rf"{IN}{name}\b", it) for it in every)]


def keys(names):
    """A key for each mutant that stays the same when its lines move. Mutants that read the same are numbered."""
    seen, found = Counter(), {}
    for name in names:
        plain = re.sub(r":\d+:\d+: ", ": ", name, count=1)
        seen[plain] += 1
        found[name] = f"{plain} #{seen[plain]}"
    return found


def known_survivors(caught_by):
    """The keys that SURVIVORS lists. A pull request can't excuse a mutant there that a test on main has caught."""
    lines = SURVIVORS.read_text().splitlines()
    return {line for line in lines if line and not line.startswith("# ")} - set(caught_by)


def declared(module, text):
    """What makes a file's module part of the program, with every attribute that decides when it is."""
    return re.findall(rf"^(?:#\[.*\]\n)*(?:pub(?:\(.*\))? )?mod {module}\b *[;{{]", text, re.MULTILINE)


def source_of(test, files):
    """The code that a test is made of, with everything next to it. `files` has the text of each file."""
    binary, _, name = test.partition(" ")
    if "::" in binary:
        folder = "crates/simulation/tests"
        names = (binary.split("::")[1] + ".rs", "common/mod.rs", "common/battles.rs")
        return [files.get(f"{folder}/{path}", "") for path in names]
    *module, last = name.split("::")[:-1]
    inside = "/".join(["crates/simulation/src", *module])
    parent = files.get(f"{inside}.rs" if module else f"{inside}/lib.rs", "")
    found = [*declared(last, parent), files.get(f"{inside}/{last}.rs", "")]
    return found if last != "tests" else [*found, *TESTS_BEGIN.split(parent, 1)[1:]]


def helpers(files):
    """The code outside the modules of tests that only tests can use, by the names that it gives things."""
    found = {}
    for path, text in sorted(files.items()):
        for item in ONLY_FOR_TESTS.finditer(text) if path.startswith("crates/simulation/src/") else ():
            for name in re.findall(r"\b(?:fn|const|static|struct|enum|type) (\w+)", item[0]):
                found.setdefault(name, []).append(item[0])
    return found


def made_of(test, files, helping):
    """The code that a test is made of, with all that it uses of other tests and of what only tests can use."""
    code, used = source_of(test, files), set()
    if "::" in test.partition(" ")[0]:
        return code
    for part in code:  # It grows on the way.
        for name in sorted(set(re.findall(r"\w+::tests\b|\w+", part)) - used):
            used.add(name)
            code += helping.get(name, [])
            if name.endswith("::tests"):
                code += source_of(f"simulation {name}::any", files)
    return code


def changed_tests(tests, before, after, settings):
    """Those that are not what they were. `settings` are the lines that are new in the tests' settings. One that
    only names a test changes that test, and any other can change every test."""
    lines = [line[1:].strip() for line in settings.splitlines()]
    if any(line and not line.startswith("#") and not NAMES_A_TEST.fullmatch(line) for line in lines):
        return set(tests)

    helped, helping = helpers(before), helpers(after)

    def is_changed(test):
        name = re.escape(test.partition(" ")[2])
        return made_of(test, before, helped) != made_of(test, after, helping) or re.search(rf"=(simulation::)?{name}\)", settings)

    return {test for test in tests if is_changed(test)}


def must_stay_caught(caught_by):
    """The keys of the mutants whose test this pull request changes."""
    def at(commit):
        paths = git("ls-tree", "-r", "--name-only", commit, "crates/simulation").splitlines()
        return {path: git("show", f"{commit}:{path}") for path in paths if path.endswith(".rs")}

    diff = git("diff", "--unified=0", "HEAD^1", "HEAD", "--", TEST_SETTINGS)
    settings = "\n".join(line for line in diff.splitlines() if re.match(r"\+(?!\+\+ )", line))
    changed = changed_tests(set(caught_by.values()), at("HEAD^1"), at("HEAD"), settings)
    return {key for key, test in caught_by.items() if test in changed}


def choose(every, on_changed_lines, kind, survivors, once_caught, seed):
    """The mutants to test, and those of them that have to be caught. Those that are known to survive are left out,
    because each would take as long as all tests together and change nothing."""
    key = keys(every)
    candidates = on_changed_lines if kind == "changed" else every
    critical = [name for name in candidates if CRITICAL.search(name)]
    chosen = dict.fromkeys(critical + [name for name in every if key[name] in once_caught])
    must = [name for name in chosen if key[name] not in survivors]
    room = MACHINES * SHARE - len(must)
    if room < 0:
        raise SystemExit(f"{len(must)} mutants have to be tested, more than there are machines for.")
    room = min(room // A_SAMPLED_ONE_TAKES, MACHINES_FOR_A_SAMPLE if kind == "changed" else MACHINES)
    others = [name for name in candidates if name not in chosen and key[name] not in survivors]
    return [*must, *random.Random(seed).sample(others, min(room, len(others)))], must


def share_out(names, is_slow, fields):
    """Which machine tests what. A mutant that nothing catches takes as long as all tests together, so no machine
    gets two that may be one, and one that has such a mutant gets less of the others. Those that are tested with
    others anyway go where those are."""
    beside = tested_with(names, fields)
    slow = {name for name in {*names, *fields} if is_slow(name)}

    def taken(share):
        return sum(A_SAMPLED_ONE_TAKES if name in slow else 1 for name in {*share, *(field for name in share for field in beside[name])})

    shares = [[] for _ in range(min(MACHINES, -(-taken(names) // SHARE)))]
    for name in sorted(names, key=lambda name: (name not in slow, name not in fields, not beside[name])):
        before = [(taken(share), taken([*share, name]), share) for share in shares]
        # One that takes more than there is time for, with what comes along, gets a machine to itself.
        with_room = [it for it in before if it[1] <= SHARE or not it[2]]
        if with_room:
            min(with_room, key=lambda it: (it[1] - it[0], it[0]))[2].append(name)
        elif len(shares) < MACHINES:
            shares.append([name])
        else:
            min(before, key=lambda it: it[1])[2].append(name)
    return [share for share in shares if share]


def plan(folder, kind, seed, run, survivors, once_caught, listed=listed, fields=fields):
    """Write down every mutant that is going to be tested, and which machine tests it."""
    every = listed([])
    on_changed_lines = listed(["--in-diff", str(folder / "changes.diff")]) if kind == "changed" else every
    names, must = choose(every, on_changed_lines, kind, survivors, once_caught, seed)
    key = keys(every)
    has_to_be = set(must)
    shares = share_out(names, lambda name: name not in has_to_be, fields())
    unknown = {name for name in on_changed_lines if key[name] not in survivors}
    save(folder / SHARES, {"kind": kind, "must": must, "is_whole": unknown <= set(names), "keys": {name: key[name] for name in sorted(names)},
                           "shares": shares})
    save(folder / "plan.json", {
        "format": 1, **run, "planned_at": now(), "jobs": {},
        "digests": {"Cargo.lock": hashlib.sha256(Path("Cargo.lock").read_bytes()).hexdigest()},
        # Only a pull request can have nothing to test.
        "breaks": {"ids": names, "min_score": GOAL, "may_be_empty": kind == "changed" and not names},
        "exceptions": [],
    })
    print(f"This run tests {len(names)} of {len(every)} mutants on {len(shares)} machines. {len(must)} have to be caught.")
    return len(shares)


def only(names):
    """What tells cargo-mutants to test just these. Names alone don't, because it tests every `delete field` as
    well, so a diff of their lines goes with them."""
    lines = {}
    for name in names:
        path, line = line_of(name)
        lines.setdefault(path, set()).add(line)
    diff = ""
    for path, numbers in sorted(lines.items()):
        text = Path(path).read_text().splitlines()
        diff += f"--- a/{path}\n+++ b/{path}\n"
        diff += "".join(f"@@ -{line},0 +{line},1 @@\n+{text[line - 1]}\n" for line in sorted(numbers))
    return diff, [f"--re=^{re.escape(name)}$" for name in names]


def run(folder, machine, out):
    """Test the share of one machine, and note when it did."""
    diff, chosen = only(load(folder / SHARES)["shares"][machine])
    (folder / "share.diff").write_text(diff)
    # In place, so that what an earlier job has compiled can be used.
    command = ["timeout", "--signal", "INT", str(SECONDS), "cargo", "mutants", "--in-place", "--package", "simulation",
               "--in-diff", str(folder / "share.diff"), *chosen, "--output", str(out),
               # An earlier job has run the tests without a mutation.
               "--baseline", "skip", "--timeout", "180"]
    started = now()
    code = subprocess.run(command, env={**os.environ, "NEXTEST_PROFILE": "mutants"}).returncode
    (out / "mutants.out").mkdir(parents=True, exist_ok=True)
    save(out / "mutants.out" / "ran.json", {"machine": machine, "started": started, "ended": now()})
    return 0 if code in JUDGED_LATER else code


def what_caught(log):
    """The test that failed first, or nothing if one only ran out of time. That says nothing about the mutant,
    because a slow test does so without one."""
    first = re.search(r"^ +(FAIL|TIMEOUT|SIGABRT|SIGSEGV|ABORT) \[[^]]*\] \([^)]*\) (\S+ \S+)$", log, re.MULTILINE)
    if first is None:
        raise SystemExit("A mutant was caught, but its log names no test.")
    return None if first[1] == "TIMEOUT" else first[2]


def collect(folder, results, run):
    """Put what the machines recorded beside the plan, as the proof format wants it. Returns which test caught
    each mutant, by the mutant's key."""
    planned = load(folder / SHARES)
    rows, caught_by = [], {}
    for path in sorted(results.rglob("outcomes.json")):
        ran = load(path.parent / "ran.json")
        share = planned["shares"][ran.pop("machine")]
        for outcome in load(path)["outcomes"]:
            if outcome["scenario"] == "Baseline":
                continue
            name, result = outcome["scenario"]["Mutant"]["name"], OUTCOMES[outcome["summary"]]
            # One that shares its line with one of this machine. Another machine may test it.
            if ": delete field " in name and name not in share:
                continue
            if result == "caught":
                test = what_caught((path.parent / outcome["log_path"]).read_text())
                if test is None:
                    result = "timeout"
                elif name in planned["keys"]:
                    caught_by[planned["keys"][name]] = test
            rows.append({"id": name, "outcome": result, **ran})
    save(folder / "executed.json", {"reports": []})
    save(folder / "faults.json", {**run, "results": rows})
    return caught_by


def let_through(folder):
    """Those that had to be caught and weren't. The judge finds those that were never tested."""
    must = set(load(folder / SHARES)["must"])
    return sorted(row["id"] for row in load(folder / "faults.json")["results"]
                  if row["id"] in must and row["outcome"] in ("survived", "timeout"))


def has_none_that_compile(folder):
    """Whether every mutant of the changed lines that isn't known to survive was tested, and none of them is code
    that compiles. Then there was nothing to catch. When only a sample was tested, others may compile."""
    planned = load(folder / SHARES)
    problems = [problem["kind"] for problem in load(folder / "summary.json")["problems"]]
    return planned["kind"] == "changed" and planned["is_whole"] and problems == ["no usable break"]


def report(folder):
    """What the verdict rests on, in Markdown."""
    summary, rows = load(folder / "summary.json"), load(folder / "faults.json")["results"]
    escaped = let_through(folder)
    verdict = "FAIL" if escaped and summary["verdict"] == "PASS" else summary["verdict"]
    if has_none_that_compile(folder):
        verdict = "N/A, because no mutant of the changed lines compiles"
    lines = [f"**Mutation tests: {verdict}.** The goal is {GOAL:.0%}, and all of those that have to be caught."]
    if summary.get("strict_score") is not None:
        caught = sum(row["outcome"] == "caught" for row in rows)
        usable = sum(row["outcome"] in ("caught", "survived", "timeout") for row in rows)
        lines.append(f"{caught} of {usable} mutants caught ({summary['strict_score']:.0%}).")
    if escaped:
        lines += ["", "Had to be caught, but were not:", "", *(f"- `{name}`" for name in escaped)]
    for outcome, title in (("survived", "Survivors"), ("timeout", "Ran out of time, so not caught"),
                           ("build_error", "Did not compile, so not counted"), ("invalid", "Invalid, so not counted")):
        ids = sorted(row["id"] for row in rows if row["outcome"] == outcome)
        if ids:
            lines += ["", f"{title}:", "", *(f"- `{name}`" for name in ids)]
    missing = sorted(p["id"] for p in summary["problems"] if p["kind"] == "missing break")
    if missing:
        lines += ["", "Planned, but never tested:", "", *(f"- `{name}`" for name in missing)]
    other = [p for p in summary["problems"] if p["kind"] not in ("missing break", "mutation score")]
    if other:
        lines += ["", "What is wrong with the records:", "", *(f"- {p['kind']}: {p['id']}" for p in other)]
    return "\n".join(lines)


def score(folder, results, judge, run):
    """The exit code of test-lock's judge on this run, or 1 if a mutant that had to be caught wasn't."""
    save(CAUGHT_BY, collect(folder, results, run))
    code = subprocess.run([sys.executable, str(judge), "proof", str(folder),
                           "--base", run["base"], "--head", run["head"]]).returncode
    print(report(folder))
    if has_none_that_compile(folder):
        return 0
    return code or int(bool(let_through(folder)))


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("step", choices=("plan", "run", "score"))
    step = parser.parse_args().step

    if step == "score":
        return score(PLAN, RESULTS, JUDGE, identity(load(PLAN / SHARES)["kind"]))
    if step == "run":
        # Nobody reads the example with which a mutant was caught, so no test looks for a smaller one.
        os.environ["PROPTEST_MAX_SHRINK_ITERS"] = "0"
        return run(PLAN, int(os.environ["PART"]), RESULTS)
    kind = os.environ["MUTANTS"]
    PLAN.mkdir()
    caught_by, once_caught = {}, set()
    if kind == "changed":
        diff = subprocess.run(["git", "diff", "HEAD^1", "HEAD"], check=True, capture_output=True).stdout
        (PLAN / "changes.diff").write_bytes(diff)
        caught_by = load(CAUGHT_BY)
        once_caught = must_stay_caught(caught_by)
    gone = without_mutants(listed([]))
    if gone:
        raise SystemExit(f"No mutant is in {', '.join(gone)}. Name the code that does its work now in CRITICAL_FUNCTIONS.")
    machines = plan(PLAN, kind, os.environ["GITHUB_RUN_ID"], identity(kind), known_survivors(caught_by), once_caught)
    with open(os.environ["GITHUB_OUTPUT"], "a") as output:
        output.write(f"parts={json.dumps(list(range(machines)))}\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
