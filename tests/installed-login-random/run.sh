#!/usr/bin/env bash
# Run from the project root, after make ... installed-root-base.
set -eu
h=$(cd "$(dirname "$0")" && pwd -P)
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT
for name in mrdsh init deviced mountd logind; do
  digest="$(sha256sum <build/native-$name/$name)"; export "MERIDIAN_DEPLOYED_${name^^}_SHA256=${digest%% *}"
done
export MERIDIAN_NATIVE_CLOCK="$(pwd -P)/build/native-clock.elf"
rust=(rustc --edition=2021 --crate-type=lib --emit=obj -D warnings -C panic=abort -C opt-level=s -C no-vectorize-loops -C no-vectorize-slp)
for lib in random module pty tty_input; do "${rust[@]}" src/kernel/$lib.rs -o "$scratch/$lib.o"; done
"${rust[@]}" --cfg os_installed_login_random src/kernel/protected_console.rs -o "$scratch/console.o"
"${rust[@]}" --cfg os_installed_init --cfg os_native_context --cfg os_native_gate --cfg os_service_tasks --cfg os_native_handles --cfg os_native_streams --cfg os_native_sessions --cfg os_installed_authority --cfg os_installed_login_files --cfg os_installed_login_random src/kernel/process.rs -o "$scratch/process.o"
c=(-std=c17 -Wall -Wextra -Werror -ffunction-sections -fdata-sections -Iinclude -I. -Isrc/kernel -DOS_INSTALLED_SELECTION=1 -DOS_EXT4_PROBE=1 -DOS_INSTALLED_FIRST=1 -DOS_NATIVE_STREAMS=1 -DOS_PTY_PAIRS=1 -DOS_INSTALLED_TRUST_RDSEED=1)
input=("$h/test.c" "$scratch"/*.o src/arch/x86_64/entropy.c src/kernel/random_drbg.c src/vendor/bearssl/{dec32be,enc32be,sha2small,hmac,hmac_drbg}.c)
ld=(-Wl,--gc-sections -Wl,--wrap=os_arch_seed_batch_v1,--wrap=os_drbg_clear_v1,--wrap=os_drbg_generate_v1)
# These are unreachable. Fail the whole test on ANY operation outside
# the missing-volume, empty-ledger boundary. No simulated success here.
for name in installed_stop vfs_reset ext4_probe ext4_probe_installed_home ext4_mount_visit \
            ext4_check_system disk_visit_partition disk_geometry disk_installed_inventory \
            vfs_read vfs_close vfs_open_installed vfs_stat_snapshot vfs_open_installed_dir \
            vfs_read_dir_entry vfs_close_dir ipc_installed_live scheduler_installed_reserved \
            user_space_installed_live ipc_installed_signal; do
    ld+=("-Wl,--defsym=os_${name}_v1=unexpected")
done
for cc in gcc clang; do
  echo "$cc"
  opts=(-Oz)
  if [ "$cc" = gcc ]; then opts=(-O2 -fsanitize=undefined -fno-sanitize-recover=all); fi
  "$cc" "${opts[@]}" "${c[@]}" "${input[@]}" "${ld[@]}" -o "$scratch/$cc"
  for m in 0 1 2 3; do "$scratch/$cc" "$m"; done
  "$cc" "${opts[@]}" -std=c17 -Wall -Wextra -Werror -ffunction-sections -fdata-sections \
    -Iinclude -I. -Isrc/kernel -DOS_TRUST_RDSEED=1 "$h/provider.c" \
    "$scratch/random.o" "$scratch/module.o" src/arch/x86_64/entropy.c src/kernel/random_drbg.c \
    src/vendor/bearssl/{dec32be,enc32be,sha2small,hmac,hmac_drbg}.c \
    "${ld[@]:0:2}" -o "$scratch/provider"
  for m in 0 1 2 3; do "$scratch/provider" "$m"; done
done
