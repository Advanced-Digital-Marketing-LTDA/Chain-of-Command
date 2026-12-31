#!/usr/bin/env python3
"""The mutation run, in three steps that each run in their own job.

plan   writes down which mutants are going to be tested, before any of them is
run    tests the share of one machine
score  judges what the machines recorded against the plan, in test-lock's proof format

MUTANTS says which mutants the random sample is taken from:
  changed  those on the lines that a pull request changes
  all      all of them
It is a sample on purpose, so that no machine ever takes more than 5 minutes. More machines test more.
"""
import argparse
import hashlib
import json
import math
import os
import random
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path

GOAL = 0.8
# How many mutants one machine has time for, because it compiles everything for each, and when it stops.
SAMPLE = 1
SECONDS = 225
# What cargo-mutants calls each result, and what the proof format calls it.
OUTCOMES = {"CaughtMutant": "caught", "MissedMutant": "survived", "Timeout": "timeout", "Unviable": "build_error"}
# 2 means some mutants survived, 3 that some ran out of time and 124 that this machine did. The score judges
# what was recorded.
JUDGED_LATER = (0, 2, 3, 124)
# Where the steps find each other's work, and test-lock's judge.
PLAN = Path("plan")
KIND = "kind.json"
RESULTS = Path("results")
JUDGE = Path("test-lock/plugins/test-lock/run.py")


def now():
    return datetime.now(timezone.utc).isoformat()


def load(path):
    return json.loads(Path(path).read_text())


def save(path, record):
    Path(path).write_text(json.dumps(record, indent=2) + "\n")


def commit(name):
    return subprocess.run(["git", "rev-parse", name], check=True, capture_output=True, text=True).stdout.strip()


def identity(kind):
    """Which run this is. A pull request is tested as the merge of its head into its base."""
    base, head = ("HEAD^1", "HEAD^2") if kind == "changed" else ("HEAD", "HEAD")
    policy = hashlib.sha256(Path(__file__).read_bytes() + Path(".cargo/mutants.toml").read_bytes())
    return {"repo": os.environ["GITHUB_REPOSITORY"], "base": commit(base), "head": commit(head),
            "tested": commit("HEAD"), "policy": policy.hexdigest()}


def listed(arguments):
    """The names of the mutants that cargo-mutants would test. It prints nothing at all when there are none."""
    found = subprocess.run(["cargo", "mutants", "--list", "--json", *arguments], check=True,
                           stdout=subprocess.PIPE, text=True).stdout
    return [mutant["name"] for mutant in json.loads(found)] if found.strip() else []


def shares(count, machines, seed):
    """Into how many shards the mutants are cut, and the one that each machine takes."""
    shards = math.ceil(count / SAMPLE)
    return shards, random.Random(seed).sample(range(shards), min(machines, shards))


def mutated(folder, kind):
    """What cargo-mutants is told to mutate: for a pull request, only the lines that it changes."""
    changed = ["--in-diff", str(folder / "changes.diff")] if kind == "changed" else []
    return ["--package", "simulation", *changed]


def sharded(arguments, shard, shards):
    return [*arguments, "--sharding", "round-robin", "--shard", f"{shard}/{shards}"]


def plan(folder, kind, machines, seed, run, listed=listed):
    """Write down every mutant that is going to be tested, and which machine tests which shard."""
    arguments = mutated(folder, kind)
    names = listed(arguments)
    count = len(names)
    shards, taken = shares(count, machines, seed)
    ids = [name for shard in taken for name in names[shard::shards]]
    save(folder / KIND, {"kind": kind})
    save(folder / "plan.json", {
        "format": 1, **run, "planned_at": now(), "jobs": {},
        "digests": {"Cargo.lock": hashlib.sha256(Path("Cargo.lock").read_bytes()).hexdigest()},
        # Only a pull request can have nothing to test.
        "breaks": {"ids": ids, "min_score": GOAL, "may_be_empty": kind == "changed" and count == 0},
        "exceptions": [],
    })
    print(f"{count} mutants{' on the changed lines' if kind == 'changed' else ''}. "
          f"This run tests {len(ids)} of them.")


def run(folder, kind, machines, seed, machine, out, listed=listed):
    """Test the share of one machine, and note when it did. It finds its share the way the plan did. The
    score refuses whatever isn't in the plan."""
    arguments = mutated(folder, kind)
    shards, taken = shares(len(listed(arguments)), machines, seed)
    if machine >= len(taken):
        print("The other machines test every mutant of this run.")
        return 0
    command = ["cargo", "mutants", *sharded(arguments, taken[machine], shards), "--output", str(out)]
    # The checks of every pull request run the tests without a mutation.
    command = ["timeout", "--signal", "INT", str(SECONDS), *command,
               "--jobs", "1", "--baseline", "skip", "--timeout", "180"]
    started = now()
    # Without what debuggers need, compiling takes a third less time.
    settings = {"NEXTEST_PROFILE": "mutants", "CARGO_PROFILE_DEV_DEBUG": "0"}
    code = subprocess.run(command, env={**os.environ, **settings}).returncode
    (out / "mutants.out").mkdir(parents=True, exist_ok=True)
    save(out / "mutants.out" / "ran.json", {"started": started, "ended": now()})
    return 0 if code in JUDGED_LATER else code


def collect(folder, results, run):
    """Put what the machines recorded beside the plan, as the proof format wants it."""
    rows = []
    for path in sorted(results.rglob("outcomes.json")):
        ran = load(path.parent / "ran.json")
        rows += [{"id": outcome["scenario"]["Mutant"]["name"], "outcome": OUTCOMES[outcome["summary"]], **ran}
                 for outcome in load(path)["outcomes"] if outcome["scenario"] != "Baseline"]
    save(folder / "executed.json", {"reports": []})
    save(folder / "faults.json", {**run, "results": rows})


def report(folder):
    """What the verdict rests on, in Markdown."""
    summary, rows = load(folder / "summary.json"), load(folder / "faults.json")["results"]
    lines = [f"**Mutation tests: {summary['verdict']}.** The goal is {GOAL:.0%}."]
    if summary.get("strict_score") is not None:
        caught = sum(row["outcome"] == "caught" for row in rows)
        usable = sum(row["outcome"] in ("caught", "survived", "timeout") for row in rows)
        lines.append(f"{caught} of {usable} mutants caught ({summary['strict_score']:.0%}).")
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
    """The exit code of test-lock's judge on this run."""
    collect(folder, results, run)
    code = subprocess.run([sys.executable, str(judge), "proof", str(folder),
                           "--base", run["base"], "--head", run["head"]]).returncode
    print(report(folder))
    return code


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("step", choices=("plan", "run", "score"))
    step = parser.parse_args().step

    if step == "score":
        return score(PLAN, RESULTS, JUDGE, identity(load(PLAN / KIND)["kind"]))
    # Every machine of a run works out the same shares, so the run's number only has to differ between runs.
    kind, machines, seed = os.environ["MUTANTS"], int(os.environ["MACHINES"]), os.environ["GITHUB_RUN_ID"]
    if step == "run":
        return run(PLAN, kind, machines, seed, int(os.environ["PART"]), RESULTS)
    PLAN.mkdir()
    if kind == "changed":
        diff = subprocess.run(["git", "diff", "HEAD^1", "HEAD"], check=True, capture_output=True).stdout
        (PLAN / "changes.diff").write_bytes(diff)
    plan(PLAN, kind, machines, seed, identity(kind))
    return 0


if __name__ == "__main__":
    sys.exit(main())
