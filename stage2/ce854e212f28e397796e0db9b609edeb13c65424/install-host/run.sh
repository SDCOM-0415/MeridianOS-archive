#!/bin/bash
set -euo pipefail
src=${1:?MeridianOS checkout path}
cc -std=c17 -O2 -Wall -Wextra -Werror -I"$src/include" -DOS_LIVE_INSTALLER -DOS_INSTALL_LBA=4131 "$src/src/boot/install.c" test-installer.c -o test-installer
./test-installer
python3 check-gpt.py
for f in legacy.fat uefi.fat; do
  fsck.fat -n "$f"
  mdir -i "$f" -/ ::
done
