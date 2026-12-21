#!/bin/bash
set -euo pipefail
src=${1:?MeridianOS checkout path}
cc -std=c17 -O2 -Wall -Wextra -Werror -I"$src/include" -DOS_LIVE_INSTALLER -DOS_INSTALL_LBA=4131 "$src/src/boot/install.c" test-install-data.c -o test-install-data
./test-install-data
python3 check-install-data.py
for f in *.fat; do
  fsck.fat -n "$f"
  mdir -i "$f" -/ ::
done
