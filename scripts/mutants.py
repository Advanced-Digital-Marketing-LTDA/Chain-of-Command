#!/usr/bin/env python3
"""The mutation run, in three steps that each run in their own job.

plan   writes down which mutants are going to be tested, before any of them is
run    tests the share of one machine
score  judges what the machines recorded against the plan, in test-lock's proof format

MUTANTS says which mutants:
  changed  a random sample of those on the lines that a pull request changes. It is a sample on purpose, so
           that a run never takes more than 5 minutes. The nightly run tests more.
  half     a random half of all of them, with every test
  all      every one, with every test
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
# How many mutants of a pull request one machine has time for, and when it stops.
SAMPLE = 2
SECONDS = 225
# What cargo-mutants calls each result, and what the proof format calls it.
OUTCOMES = {"CaughtMutant": "caught", "MissedMutant": "survived", "Timeout": "timeout", "Unviable": "build_error"}
# 2 means some mutants survived, 3 that some ran out of time and 124 that this machine did. The score judges
# what was recorded.
JUDGED_LATER = (0, 2, 3, 124)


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


def shares(count, machines, kind, seed):
    """Into how many shards the mutants are cut, and the one that each machine takes."""
    shards = {"changed": math.ceil(count / SAMPLE), "half": 2 * machines, "all": machines}[kind]
    return shards, random.Random(seed).sample(range(shards), min(machines, shards))


def sharded(arguments, shard, shards):
    return [*arguments, "--sharding", "round-robin", "--shard", f"{shard}/{shards}"]


def plan(folder, kind, machines, seed, run, arguments, listed=listed):
    """Write down every mutant that is going to be tested, and which machine tests which shard."""
    count = len(listed(arguments))
    shards, taken = shares(count, machines, kind, seed)
    ids = [name for shard in taken for name in listed(sharded(arguments, shard, shards))]
    save(folder / "shares.json", {"kind": kind, "arguments": arguments, "shards": shards, "taken": taken})
    save(folder / "plan.json", {
        "format": 1, **run, "planned_at": now(), "jobs": {},
        "digests": {"Cargo.lock": hashlib.sha256(Path("Cargo.lock").read_bytes()).hexdigest()},
        # Only a pull request can have nothing to test.
        "breaks": {"ids": ids, "min_score": GOAL, "may_be_empty": kind == "changed" and count == 0},
        "exceptions": [],
    })
    print(f"{count} mutants{' on the changed lines' if kind == 'changed' else ''}. "
          f"This run tests {len(ids)} of them.")


def run(folder, machine, out):
    """Test the share of one machine, and note when it did."""
    share = load(folder / "shares.json")
    if machine >= len(share["taken"]):
        print("The other machines test every mutant of this run.")
        return 0
    command = ["cargo", "mutants", *sharded(share["arguments"], share["taken"][machine], share["shards"]),
               "--output", str(out)]
    environment = dict(os.environ)
    if share["kind"] == "changed":
        # The other jobs of the pull request run the tests without a mutation.
        command = ["timeout", "--signal", "INT", str(SECONDS), *command,
                   "--jobs", "1", "--baseline", "skip", "--timeout", "180"]
        environment["NEXTEST_PROFILE"] = "mutants"
    else:
        command += ["--jobs", "2"]
    started = now()
    code = subprocess.run(command, env=environment).returncode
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
    steps = parser.add_subparsers(dest="step", required=True)
    for name in ("plan", "run", "score"):
        step = steps.add_parser(name)
        step.add_argument("folder", type=Path, help="holds the plan")
        if name == "run":
            step.add_argument("out", type=Path, help="receives what cargo-mutants records")
        if name == "score":
            step.add_argument("results", type=Path, help="holds what every machine recorded")
            step.add_argument("judge", type=Path, help="test-lock's run.py")
    args = parser.parse_args()

    if args.step == "run":
        return run(args.folder, int(os.environ["PART"]), args.out)
    if args.step == "score":
        kind = load(args.folder / "shares.json")["kind"]
        return score(args.folder, args.results, args.judge, identity(kind))
    kind = os.environ["MUTANTS"]
    arguments = ["--package", "simulation"]
    args.folder.mkdir(parents=True)
    if kind == "changed":
        diff = args.folder / "changes.diff"
        diff.write_bytes(subprocess.run(["git", "diff", "HEAD^1", "HEAD"], check=True, capture_output=True).stdout)
        arguments += ["--in-diff", str(diff)]
    # Every machine of a run reads the same shares, so the run's number only has to differ between runs.
    plan(args.folder, kind, int(os.environ["MACHINES"]), os.environ["GITHUB_RUN_ID"], identity(kind), arguments)
    return 0


if __name__ == "__main__":
    sys.exit(main())
