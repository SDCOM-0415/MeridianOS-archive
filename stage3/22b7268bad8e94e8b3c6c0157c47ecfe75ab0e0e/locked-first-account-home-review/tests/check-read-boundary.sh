#!/bin/bash
set -eu
rlib=$1
out=$2
mkdir -p "$out"
cat >"$out/no_mutators.rs" <<'RS'
#![no_std]
use meridian_slot::ordered::{Binding,home::catalogue::claims::published::Stable};
pub fn rejected(source:&mut dyn Stable,id:&Binding,page:&[u8;4096]){
    source.write(id,1,page);
    source.flush(id);
}
RS
cat >"$out/no_unfenced.rs" <<'RS'
#![no_std]
use meridian_slot::ordered::{audit::Source,home::{Workspace,catalogue::claims::published::{verify,Published,Fence}}};
pub fn rejected(source:&mut dyn Source,p:&Published<'_>,f:&Fence,w:&mut Workspace) {
    let _ = verify(source,p,f,w);
}
RS
for entry in no_mutators no_unfenced; do
  if rustc --edition=2021 --crate-type=rlib -Cpanic=abort --extern "meridian_slot=$rlib" \
    "$out/$entry.rs" -o "$out/rejected.rlib" >"$out/$entry.log" 2>&1;then exit 1;fi
  if [ "$entry" = no_mutators ];then
    grep -E 'no method named .*write' "$out/$entry.log" | head -1
    grep -Eq 'no method named .*write' "$out/$entry.log"
    grep -E 'no method named .*flush' "$out/$entry.log" | head -1
    grep -Eq 'no method named .*flush' "$out/$entry.log"
  else
    grep -E 'expected trait .*Stable.*found trait .*Source' "$out/$entry.log"
  fi
  echo "$entry expected refusal $(sha256sum "$out/$entry.log"|cut -d' ' -f1)"
done
