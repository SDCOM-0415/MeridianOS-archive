#!/usr/bin/env bash
# Usage: bash run.sh /path/to/MeridianOS /path/to/NEW-scratch-directory
# The second argument is created by this script. No QEMU or network.
set -euo pipefail
export LC_ALL=C TZ=UTC
[[ $# == 2 ]]
sha=0025c882271fb572fd359b3c1e9b7ad638a290ca
qa=$(cd -- "$(dirname -- "$0")" && pwd)
source_tree=$(cd -- "$1" && pwd)
[[ $(git -C "$source_tree" rev-parse "$sha^{tree}") == 955705028bd1162867a18e033a256dd461a5b6bc ]]
mkdir -m 700 -- "$2"
cd -- "$2"
git -C "$source_tree" archive "$sha" | tar -xf -
cp "$qa/map_bench.c" .
printf 'main=%s\n' "$sha"
uname -mrs
rustc -V
clang --version | head -n 1
ld.lld --version
make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 native-init native-mountd
sha256sum -c <<'INPUTS'
c59d7578fdf6024cf86fc0d0ce33cd4ab22508be9ed6eb76d9ea8415b9de67f3  build/native-init/init
c9f30d1ef19f79209bde4645f41a47d1bfe76755b058b62fc23f23efaae8eaa9  build/native-mountd/mountd
INPUTS
common=(--edition=2021 --crate-type=lib --emit=obj -D warnings -C panic=abort
        -C opt-level=2 -C no-vectorize-loops -C no-vectorize-slp -C no-redzone=yes)
cfg=(--cfg os_installed_init --cfg os_native_context --cfg os_native_gate
     --cfg os_service_tasks --cfg os_native_handles --cfg os_native_streams)
rustc "${common[@]}" src/arch/x86_64/early_elf.rs -o elf.o
rustc "${common[@]}" -C opt-level=s "${cfg[@]}" src/kernel/user_space.rs -o space.o
sha256sum map_bench.c elf.o space.o
nm -S -C space.o | grep -E 'Map::intact|os_user_space_installed_(live|output)_v1'
cc=(-std=c17 -Wall -Wextra -Werror -O2 -Iinclude map_bench.c space.o elf.o -Wl,--gc-sections)
clang -DCOUNTING "${cc[@]}" -o count
clang "${cc[@]}" -o measure
timeout 15s ./count build/native-init/init build/native-mountd/mountd
timeout 30s ./measure build/native-init/init build/native-mountd/mountd
