#!/bin/bash
set -euo pipefail
src=$(realpath "$1")
out=$(realpath "$2")
[[ -d "$out" && ! -L "$out" && -z "$(ls -A "$out")" && $(id -u) != 0 ]]
cd "$src"
rustc --edition=2021 --crate-type rlib --crate-name meridian_installed_root --cfg mrd_system_manifest_v1 -D warnings src/resources/installed_root.rs -o "$out/libmeridian_installed_root.rlib"
rustc --edition=2021 --crate-type rlib --crate-name meridian_root_probe --cfg mrd_offline_root -D warnings src/kernel/ext4_probe.rs -o "$out/libmeridian_root_probe.rlib"
cp src/resources/root_image.rs "$out/"
python3 - "$out" <<'PY'
from pathlib import Path
import sys
source=Path('src/resources/system_package.rs').read_text()
lo=source.index('pub(super) fn image_option(')
hi=source.index('\n}',lo)+2
Path(sys.argv[1], 'option.rs').write_text(source[lo:hi])
PY
cat > "$out/guard.rs" <<'RS'
#![forbid(unsafe_code)]
#[allow(dead_code)]
mod root_image;
mod receiver { include!("option.rs"); }
use std::{ffi::OsString,fs,os::unix::fs::MetadataExt};
fn main() {
    let options: &[(&[&str],bool)]=&[
        (&["verify-system","BYTES","SHA256","--root-image"],true),
        (&["verify-system","BYTES","SHA256","--target-layout"],false),
        (&["verify","BYTES","SHA256","--root-image"],false),
        (&["--root-image","BYTES","SHA256","verify-system"],false),
        (&["verify-system","BYTES","SHA256","--root-image","trailing"],false),
        (&["verify-system","BYTES","SHA256","--target-layout","--root-image"],false),
        (&["verify-system","BYTES","SHA256","--root-image","--target-layout"],false),
        (&["verify-system","BYTES","SHA256"],false),
        (&["verify-system","--root-image"],false),
        (&["manifest","--root-image"],false),
        (&[],false),
    ];
    for (items,expect) in options {
        let input:Vec<_>=items.iter().map(OsString::from).collect();
        let (out,write)=receiver::image_option(&input);
        assert_eq!(write,*expect);
        assert_eq!(out,if write { &input[..3] } else { &input });
    }
    println!("option classifier passed {} checks; no actual deployment inputs",options.len());
    let metadata=fs::symlink_metadata("/usr/bin/sha256sum").unwrap();
    if metadata.uid()!=0 || !metadata.is_file() || metadata.mode()&0o6022!=0 {
        let err=root_image::checksum().unwrap_err();
        assert!(err.to_string().contains("expected trusted host tools"));
        println!("actual unmodified checksum path non-system metadata rejected");
    } else {
        println!("actual SHA utility ownership check negative skipped: trusted installation");
    }
}
RS
rustc --edition=2021 -D warnings -C overflow-checks=yes \
    --extern meridian_installed_root="$out/libmeridian_installed_root.rlib" \
    --extern meridian_root_probe="$out/libmeridian_root_probe.rlib" "$out/guard.rs" -o "$out/guard"
(cd "$out"; ./guard)
