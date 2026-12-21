#!/bin/sh
set -eu
base=$(dirname "$0")
make -s tools build/test-shell
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
cc -std=c17 -DOS_SHELL_HOST_TEST -Wall -Wextra -Werror -Iinclude -Ibuild/generated \
  -I"$(make -s tools-dir)" "$base/help_topics.c" src/kernel/shell.c src/kernel/shell_tools.c \
  src/kernel/shell_files.c src/kernel/tty.c src/kernel/locale.c src/arch/x86_64/platform.c \
  build/host/tty_input.o build/host/ramfs.o -o "$tmp/topics"
"$tmp/topics"
python3 - <<'PY'
from pathlib import Path
import re
glyphs = Path("src/kernel/shell_glyphs.h").read_text()
chars = [int(c,16) for c in re.findall(r"^        \{0x(....),",glyphs,re.M)]
assert len(chars) == int(re.search(r"glyphs\[(\d+)\]",glyphs)[1])
assert chars == sorted(set(chars))
used = set(c for c in Path("src/kernel/shell_help.h").read_text() if ord(c)>127)
assert all(ord(c) in chars for c in used)
print("PASS: complete help bitmap coverage",len(used),"characters;",len(chars),"sorted unique glyphs")
PY
