#!/bin/bash
set -eu
work=$1;images=$2
for layout in 1 2; do
  for mode in 0 1 2;do
    TRACE_FILE="$work/$layout.$mode.trace" "$work/host" "$layout" "$mode" "$images"
  done
  for mode in 1 2;do cmp "$work/$layout.0.trace" "$work/$layout.$mode.trace";done
  printf 'Layout %s identical ordered sector addresses SHA256=' "$layout"
  sha256sum < "$work/$layout.0.trace" |cut -d' ' -f1
done
