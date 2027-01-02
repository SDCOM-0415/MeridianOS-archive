set -eu
git -C repo show HEAD:src/kernel/installed_mount_trace.rs > qa/base_trace.rs
sed 's|../repo/src/kernel/installed_mount_trace.rs|base_trace.rs|' qa/replies.rs > qa/base_replies.rs
for period in first periodic; do
  flags=(); if test "$period" = periodic; then flags+=(--cfg os_installed_mount_periodic_trace); fi
  for opt in 0 2; do
    rustc --edition=2021 -A dead_code -C opt-level="$opt" "${flags[@]}" qa/base_replies.rs -o "qa/base-$period-$opt"
    rustc --edition=2021 -A dead_code -C opt-level="$opt" "${flags[@]}" --cfg candidate qa/replies.rs -o "qa/candidate-$period-$opt"
    python3 qa/verify.py "qa/base-$period-$opt" "qa/candidate-$period-$opt" > "$period-$opt.log"
  done
done
grep PASS first-*.log periodic-*.log
