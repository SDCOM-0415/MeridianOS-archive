#!/usr/bin/env bash
set -euo pipefail
ulimit -c 0
bad=0
total=0
for vol in 1 2; do
    for id in $(seq 0 28); do
        echo "VOLS=$vol CASE=$id"
        if CASE="$id" VOLS="$vol" timeout 10 "$1/test" --nocapture; then :
        else echo "FAILED VOLS=$vol CASE=$id"; bad=$((bad+1)); fi
        total=$((total+1))
    done
done
echo "TOTAL=$total FAILED=$bad"
test "$bad" = 0
