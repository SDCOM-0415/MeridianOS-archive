set -euo pipefail
cd "$(dirname "$0")/.."
d=$PWD
python3 -B - <<'PY'
from pathlib import Path
s=Path('candidate.c').read_text()
i=s.index('static void copy_payload')
t=s[i:s.index('\n}\n',i)+3]
assert t.count('memcpy')==2
Path('standalone/helper.h').write_text(t)
PY
cd standalone
common=(-std=c17 -O2 -Wall -Wextra -Werror -ffreestanding -fno-builtin -mno-red-zone -mno-sse -mno-sse2 -mno-mmx)
for cc in gcc clang;do
  flags=()
  if [ "$cc" = gcc ];then flags+=(-fsanitize=undefined -fno-sanitize-recover=all);fi
  "$cc" "${common[@]}" "${flags[@]}" boundary.c -o "$cc-bounds"
  "./$cc-bounds"
done
clang "${common[@]}" -Dmemcpy=mrd_old_copy -Dmemset=mrd_old_set -Dmemmove=mrd_old_move -c ../repo/src/kernel/runtime.c -o old.o
clang "${common[@]}" -DBENCH boundary.c old.o -o latency
./latency
