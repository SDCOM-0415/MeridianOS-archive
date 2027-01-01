set -eu
: "${SRC:?}"
rustc --edition=2021 -D warnings --crate-type lib --emit=obj -O -C panic=abort "$SRC/src/kernel/sched_policy.rs" -o policy.o
rustc --edition=2021 -D warnings --crate-type staticlib -O -C panic=abort observe.rs -o observe.a
for cc in gcc clang; do
    flags=()
    if test "$cc" = gcc; then flags+=(-fsanitize=undefined -fno-sanitize-recover=all); fi
    "$cc" -Wall -Wextra -Werror -O2 -std=c17 -DOS_INSTALLED_MOUNT_TRACE=1 \
          -I"$SRC/include" -I"$SRC/src/kernel" -ffunction-sections -fdata-sections \
          "${flags[@]}" sched.c "$SRC/src/kernel/scheduler.c" policy.o observe.a \
          -Wl,--gc-sections -o "sched-$cc"
done
