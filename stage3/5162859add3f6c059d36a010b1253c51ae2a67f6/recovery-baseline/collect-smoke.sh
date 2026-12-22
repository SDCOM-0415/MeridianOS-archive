#!/usr/bin/env bash
# Run from the tested checkout. Arguments: evidence directory, Make BUILD path.
set -euo pipefail
out=$(realpath -m "${1:?evidence directory}")
build=${2:-build}
mkdir -p "$out"
status=0
for firmware in uefi bios; do
    dest="$out/$firmware"
    mkdir -p "$dest"
    marker=$(mktemp)
    rc=0
    make "BUILD=$build" "smoke-$firmware" 2>&1 | tee "$dest/make-smoke.log" || rc=$?
    printf '%d\n' "$rc" > "$dest/exit-code"
    if [[ -d "$build" ]]; then
        while IFS= read -r -d '' path; do
            name=${path##*/}
            if [[ $name == *.ppm ]]; then
                python3 - "$path" "$dest/${name%.ppm}.png" <<'PY'
import sys
from PIL import Image
with Image.open(sys.argv[1]) as image:
    image.save(sys.argv[2], optimize=True)
PY
            else
                cp -- "$path" "$dest/$name"
            fi
        done < <(find "$build" -maxdepth 1 -type f -newer "$marker" \( -name 'qemu-*.log' -o -name 'qemu-*.ppm' \) -print0)
    fi
    (( rc == 0 )) || status=1
done
exit "$status"
