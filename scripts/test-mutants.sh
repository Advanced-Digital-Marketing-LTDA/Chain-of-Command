#!/usr/bin/env bash
# Tests one part of the mutants on one machine.
#
# MUTANTS says which ones:
#   changed  a random sample of those on the lines that a pull request changes, in under 5 minutes
#   half     a random half of all of them, with every test
#   all      every one, with every test
# PART is the number of this part, from 0, and PARTS is how many there are.
set -euo pipefail

# How many mutants of a pull request one machine has time for, and when it stops.
sample=4
seconds=225

arguments=(--package simulation)
run=()
case $MUTANTS in
    changed)
        diff=$(mktemp)
        git diff HEAD^1 HEAD > "$diff"
        arguments+=(--in-diff "$diff")
        count=$(cargo mutants --list "${arguments[@]}" | wc -l)
        shards=$(((count + sample - 1) / sample))
        # The other jobs of the pull request run the tests without a mutation.
        arguments+=(--jobs 1 --baseline skip --timeout 180)
        run=(timeout --signal INT "$seconds")
        export NEXTEST_PROFILE=mutants
        echo "$count mutants on the changed lines."
        ;;
    half)
        shards=$((PARTS * 2))
        arguments+=(--jobs 2)
        ;;
    all)
        shards=$PARTS
        arguments+=(--jobs 2)
        ;;
    *)
        echo "MUTANTS is changed, half or all, not $MUTANTS." >&2
        exit 1
        ;;
esac

if [[ "$shards" -eq 0 ]]; then
    exit 0
fi

# Every machine shuffles the shards in the same way and takes its own.
mapfile -t shuffled < <(shuf --input-range "0-$((shards - 1))" --random-source <(yes "$GITHUB_RUN_ID"))
if [[ "$PART" -ge "$shards" ]]; then
    echo "The other parts test every mutant."
    exit 0
fi

code=0
"${run[@]}" cargo mutants "${arguments[@]}" --sharding round-robin --shard "${shuffled[$PART]}/$shards" || code=$?
# 2 means some mutants survived, 3 that some ran out of time and 124 that this machine did. The
# score judges what was tested.
case $code in
    0 | 2 | 3 | 124) ;;
    *) exit "$code" ;;
esac
