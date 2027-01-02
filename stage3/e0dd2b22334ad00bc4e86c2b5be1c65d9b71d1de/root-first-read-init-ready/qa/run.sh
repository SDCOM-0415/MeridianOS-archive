#!/usr/bin/env bash
set -euo pipefail
ulimit -c 0
bad=0
total=0
for vol in 1 2; do
    for id in 0 5 7 8 9 10 13 28 36 37 38 39 40 41 42 43 44 45 46; do
        echo "VOLS=$vol CASE=$id"
        if CASE="$id" VOLS="$vol" timeout 10 "$1/test" --nocapture; then :
        else echo "FAILED VOLS=$vol CASE=$id"; bad=$((bad+1)); fi
        total=$((total+1))
    done
done
echo "TOTAL=$total FAILED=$bad"
test "$bad" = 0
