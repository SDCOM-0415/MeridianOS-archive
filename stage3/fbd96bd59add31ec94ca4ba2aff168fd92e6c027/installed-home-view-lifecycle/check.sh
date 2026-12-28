#!/usr/bin/env bash
# Run from a clean public MeridianOS checkout. No host block access or target execution.
set -euo pipefail
export LC_ALL=C TZ=UTC VERSION=dev SOURCE_DATE_EPOCH=1798050328
src=$(cd "$(dirname "$0")" && pwd -P)
tmp=$(mktemp -d)
trap 'rm -f -- "$tmp"/*.rlib "$tmp"/*.rs "$tmp"/*.a "$tmp"/check; rmdir "$tmp"' EXIT
case "$(git rev-parse HEAD)" in
    2ce58f4cbad04bcba6a46948fc2f30a03d5e76f9|fbd96bd59add31ec94ca4ba2aff168fd92e6c027) ;;
    *) echo 'Use an exact source commit listed in HOST.md' >&2; exit 2 ;;
esac
git log -1 --format='%H %T'
test -z "$(git status --porcelain)"
rustc --version
gcc --version | head -n 1
clang --version | head -n 1
make REPRODUCIBLE=1 tools
make -j2 REPRODUCIBLE=1 build/installed-root/boot/reader.rs.obj build/installed-root/boot/vfs.obj
sha256sum build/installed-root/boot/{reader.rs,vfs}.obj
for name in mrdsh deviced init logind mountd; do
    f=build/native-$name/$name
    test -f "$f" && test ! -L "$f" && test -s "$f" && test "$(stat -c %h "$f")" = 1 || exit 1
    hash=$(sha256sum <"$f")
    export "MERIDIAN_DEPLOYED_${name^^}_SHA256=${hash%% *}"
done
cat > "$tmp/bindings.rs" <<'RS'
extern crate meridian_view;
extern crate meridian_vfs;
RS
for cc in gcc clang; do
    if [[ $cc == gcc ]]; then
        flags=(-O2 -fsanitize=undefined -fno-sanitize-recover=all)
        opt=2
    else
        flags=(-Oz)
        opt=z
    fi
    rust=(rustc --edition=2021 -Dwarnings -Cpanic=abort -Ccodegen-units=1 -Copt-level="$opt" --out-dir "$tmp")
    echo "host=$cc rust_opt=$opt"
    "${rust[@]}" --crate-type=rlib --crate-name=meridian_installed_root --cfg mrd_system_manifest_v1 src/resources/installed_root.rs
    "${rust[@]}" --crate-type=rlib --crate-name=meridian_view --cfg os_installed_selection --cfg os_installed_defaults \
        --extern meridian_installed_root="$tmp/libmeridian_installed_root.rlib" src/boot/installed/reader.rs
    "${rust[@]}" --crate-type=rlib --crate-name=meridian_vfs --cfg os_installed_selection src/kernel/vfs_read.rs
    "${rust[@]}" --crate-type=staticlib --crate-name=bindings -L "dependency=$tmp" \
        --extern meridian_view="$tmp/libmeridian_view.rlib" --extern meridian_vfs="$tmp/libmeridian_vfs.rlib" "$tmp/bindings.rs"
    "$cc" -std=c17 -Wall -Wextra -Werror "${flags[@]}" -ffunction-sections -fdata-sections \
        -Iinclude -DOS_INSTALLED_DEFAULTS=1 "$src/lifecycle.c" "$tmp/libbindings.a" \
        -Wl,--gc-sections -lpthread -ldl -lm -o "$tmp/check"
    "$tmp/check"
done
