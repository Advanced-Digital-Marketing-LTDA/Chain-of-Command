#!/usr/bin/env bash
# Adds up the cargo-mutants results found under a folder, lists the mutants that survived,
# and fails when fewer than 80% were killed.
set -euo pipefail

goal=80
cd "$1"
mapfile -d '' results < <(find . -name outcomes.json -print0)

if [[ "${#results[@]}" -eq 0 ]]; then
    echo "No mutants to test."
    exit 0
fi

# A mutant that makes the tests run forever counts as killed. One that doesn't compile isn't counted.
killed=$(jq -s 'map(.caught + .timeout) | add' "${results[@]}")
survived=$(jq -s 'map(.missed) | add' "${results[@]}")
total=$((killed + survived))

if [[ "$total" -eq 0 ]]; then
    echo "None of the mutants compiled."
    exit 0
fi

echo "**$killed of $total mutants killed ($((killed * 100 / total))%). The goal is $goal%.**"
if [[ "$survived" -gt 0 ]]; then
    echo
    echo "Survivors:"
    echo
    jq -r '.outcomes[] | select(.summary == "MissedMutant") | "- `\(.scenario.Mutant.name)`"' "${results[@]}" | sort
fi

[[ $((killed * 100)) -ge $((goal * total)) ]]
