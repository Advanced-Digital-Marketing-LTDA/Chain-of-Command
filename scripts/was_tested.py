#!/usr/bin/env python3
"""Checks that a commit on main was tested before it was merged, because main isn't tested again.

The checks of its pull request must have run on exactly these files, after its merge into main at that time, and
all of them must have passed.
"""
import json
import os
import subprocess
import sys

WORKFLOW = "checks.yml"
# The checks leave a record with this name and the git tree that they have tested.
RECORD = "tested-tree-"
# What has to have run. A matrix or a called workflow adds more to these names. The mutation tests are left out
# because a pull request that doesn't touch the simulation skips them, and `mutation-goal` judges that.
NEEDED = ("lints", "mutation-scorer", "tests", "builds", "mutation-goal")


def problems(files, tested, run, jobs):
    """What is missing from the proof. `files` is the git tree of main, `run` is the newest run of the pull
    request's checks, `tested` are the git trees that it says it has tested and `jobs` are its jobs."""
    found = []
    if files not in tested:
        found.append("Main has other files than the checks had, so this code was never tested.")
    if run is None:
        return [*found, "The checks never ran on the pull request's last commit."]
    if run["status"] != "completed":
        return [*found, "The pull request was merged before its checks were done. Run this job again once they are."]
    if run["conclusion"] != "success":
        found.append(f"The checks of the pull request ended with: {run['conclusion']}.")
    for needed in NEEDED:
        its = [job for job in jobs if job["name"].split(" ")[0] == needed]
        if not its:
            found.append(f"{needed} never ran.")
        found += [f"{job['name']} ended with: {job['conclusion']}." for job in its if job["conclusion"] != "success"]
    return found


def ask(path):
    return json.loads(subprocess.run(["gh", "api", path], check=True, capture_output=True, text=True).stdout)


def pages(path, key):
    page, found = 1, []
    while more := ask(f"{path}?per_page=100&page={page}")[key]:
        found += more
        page += 1
    return found


def main():
    repo, commit = f"repos/{os.environ['GITHUB_REPOSITORY']}", os.environ["GITHUB_SHA"]
    merged = [pull for pull in ask(f"{repo}/commits/{commit}/pulls") if pull["merge_commit_sha"] == commit]
    if not merged:
        print(f"::error::{commit} came to main without a pull request, so nothing has tested it.")
        return 1
    pull = merged[0]
    head = pull["head"]["sha"]
    runs = ask(f"{repo}/actions/workflows/{WORKFLOW}/runs?head_sha={head}&event=pull_request")["workflow_runs"]
    run = max(runs, key=lambda it: it["run_number"], default=None)
    jobs = pages(f"{repo}/actions/runs/{run['id']}/jobs", "jobs") if run else []
    records = pages(f"{repo}/actions/runs/{run['id']}/artifacts", "artifacts") if run else []
    tested = {it["name"].removeprefix(RECORD) for it in records if it["name"].startswith(RECORD)}
    found = problems(ask(f"{repo}/git/commits/{commit}")["tree"]["sha"], tested, run, jobs)
    for problem in found:
        print(f"::error::Pull request {pull['number']}: {problem}")
    if not found:
        print(f"Pull request {pull['number']} was tested as exactly this code: {run['html_url']}")
    return int(bool(found))


if __name__ == "__main__":
    sys.exit(main())
