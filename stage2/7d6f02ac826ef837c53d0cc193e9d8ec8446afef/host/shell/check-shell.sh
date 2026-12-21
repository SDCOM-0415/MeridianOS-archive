#!/bin/sh
set -eu
echo "From source root. Host-only fixture with fake storage and no guest disks."
cc --version | head -1
temp=$(mktemp -d)
trap 'rm -rf "$temp"' EXIT
printf '#define OS_BUILD_VERSION "dev"\n' > "$temp/os_build_version.h"
flags="-std=c11 -Wall -Wextra -Werror -Iinclude -I. -I$temp"
for opts in "" "-DOS_SHELL_INSTALLER=0" "-DOS_SHELL_LOCALE=0" "-DOS_SHELL_TOOLS=0" "-DOS_SHELL_HOST_TEST"; do
  echo "Checking Shell syntax: $opts"
  files="src/kernel/shell.c"
  if [ "$opts" != "-DOS_SHELL_TOOLS=0" ]; then files="$files src/kernel/shell_tools.c"; fi
  if [ "$opts" != "-DOS_SHELL_LOCALE=0" ]; then files="$files src/kernel/locale.c"; fi
  cc $flags $opts -fsyntax-only $files
done
python3 - <<'PY'
from pathlib import Path
import re
glyphs={int(v,16) for v in re.findall(r'\{0x([0-9a-fA-F]+), \{', Path('src/kernel/shell_glyphs.h').read_text())}
for name in ['locale.c', 'shell_help.h']:
    missing={c for c in Path('src/kernel/'+name).read_text() if ord(c)>127 and ord(c) not in glyphs}
    assert not missing, missing
print("PASS: no missing CJK glyphs")
PY
cc $flags -ffunction-sections -fdata-sections -Wl,--gc-sections -fsanitize=undefined \
 "$(dirname "$0")/check-shell.c" src/kernel/locale.c -o "$temp/check-shell"
"$temp/check-shell"
