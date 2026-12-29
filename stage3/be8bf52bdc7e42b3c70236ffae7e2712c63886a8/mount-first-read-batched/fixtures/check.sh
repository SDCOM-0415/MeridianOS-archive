#!/bin/bash
set -euo pipefail
t=$(cd "$(dirname "$0")" && pwd)
work=$1; images=$2
for cc in clang gcc; do
 w="$work/$cc"
 bash "$t/compile.sh" "$w" "$cc"
 for opt in off login;do
  echo "Suite $cc login profile=$opt"
  bash "$t/link.sh" "$w" "$cc" "$opt"
  bash "$t/run.sh" "$w" "$images"
 done
done
