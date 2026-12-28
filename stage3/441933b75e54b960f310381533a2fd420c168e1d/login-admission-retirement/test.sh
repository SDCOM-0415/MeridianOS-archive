#!/bin/bash
set -eu
m=$(mktemp -d); trap 'rm -rf "$m"' EXIT
python3 - "$1" "$m/live.rs" <<'PY'
from pathlib import Path
import sys
src=Path(sys.argv[1]).resolve()/'src/kernel'
def piece(name,first,last):
 t=(src/name).read_text()
 i=t.index(first)
 return t[i:t.index(last,i)]
s=piece('installed_supervisor.rs','fn supervise(stop: bool)','\n#[no_mangle]')
c=piece('installed_children.rs','pub(crate) fn close_login(','\nstatic LAUNCH:')
p=piece('installed_authority.rs','const ABSENT:', 'const REVOKED:')
p+='const REVOKED: u32 = 6;'
Path(sys.argv[2]).write_text(p+'\n'+s+'\nmod process_init { pub mod children { use super::super::*;'+c+'}}\n')
PY
for opt in 0 2 z; do
  MRD_SRC="$1" MRD_EXTRACT="$m/live.rs" rustc --edition=2021 -Dwarnings -Copt-level="$opt" -Coverflow-checks=yes "$2" -o "$m/fixture"
  "$m/fixture"
done
