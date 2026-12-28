#!/usr/bin/env bash
set -euo pipefail
here=$(dirname "$(realpath "$0")")
src=$(realpath "$1")
out=$(realpath "$2")
export MRD_TEST_TOOLS=$(realpath "$3")
[[ -d "$out" && ! -L "$out" && -z "$(ls -A "$out")" && $(id -u) != 0 ]]
export MRD_TEST_HASH="$out/sha256sum"
cp /usr/bin/sha256sum "$MRD_TEST_HASH"
rustc -V
cd "$src"
# Only in this separate test copy: locate the existing verified, non-root
# e2fsprogs unpacking instead of the production system installation.
python3 - "$out" <<'PY'
from pathlib import Path
import sys
out=Path(sys.argv[1])
s=Path("src/resources/root_image.rs").read_text()
assert s.count("fn tool(")==1
s=s.replace('command("/usr/bin/sha256sum")','command(env!("MRD_TEST_HASH"))')
s=s.replace('format!("/usr/sbin/{name}")','format!("{}/usr/sbin/{name}", env!("MRD_TEST_TOOLS"))')
s=s.replace('let config = "/etc/mke2fs.conf";','let config = concat!(env!("MRD_TEST_TOOLS"),"/etc/mke2fs.conf");')
s=s.replace('meta.uid() == 0 && meta.mode()', 'meta.uid() == fs::metadata(".")?.uid() && meta.mode()')
s=s.replace('.env("MKE2FS_CONFIG", config);','.env("MKE2FS_CONFIG",config).env("LD_LIBRARY_PATH",concat!(env!("MRD_TEST_TOOLS"),"/usr/lib/x86_64-linux-gnu"));')
# Only this synthetic suite: ordinary I/O failures immediately before a
# link, after a link and before a directory sync. No concurrent processes.
assert s.count('fs::hard_link(TEMP, FINAL)?;') == 1
s=s.replace('fs::hard_link(TEMP, FINAL)?;', '''let fault = exercise::FAULT.swap(0, std::sync::atomic::Ordering::Relaxed);
        if fault == 1 { fs::write(FINAL, b"prior")?; }
        if fault == 2 { fs::write(".root.ext4.work/extra", b"prior")?; }
        if fault == 3 { exercise::FAULT.store(3, std::sync::atomic::Ordering::Relaxed); }
        fs::hard_link(TEMP, FINAL)?;''')
assert s.count('File::open(".")?.sync_all()?;') == 1
s=s.replace('File::open(".")?.sync_all()?;', '''if exercise::FAULT.swap(0, std::sync::atomic::Ordering::Relaxed) == 3 {
                return Err(io::Error::other("synthetic directory sync failure"));
            }
            File::open(".")?.sync_all()?;''')
(out/'root_image.rs').write_text(s+'\n#[cfg(test)] mod exercise;\n')
(out/'suite.rs').write_text('#![forbid(unsafe_code)]\nmod root_image;\n')
PY
mkdir "$out/root_image"
cp "$here/exercise.rs" "$out/root_image/"
for opt in 2 z; do
  rustc --edition=2021 -C opt-level="$opt" -C overflow-checks=yes --crate-type rlib --crate-name meridian_installed_root --cfg mrd_system_manifest_v1 -D warnings src/resources/installed_root.rs -o "$out/libmeridian_installed_root.rlib"
  rustc --edition=2021 -C opt-level="$opt" -C overflow-checks=yes --crate-type rlib --crate-name meridian_root_probe --cfg mrd_offline_root -D warnings src/kernel/ext4_probe.rs -o "$out/libmeridian_root_probe.rlib"
  wd="$out/ordinary-$opt"
  mkdir -m 0700 "$wd"
  rustc --edition=2021 --test -D warnings -C opt-level="$opt" -C overflow-checks=yes \
    --extern meridian_installed_root="$out/libmeridian_installed_root.rlib" \
    --extern meridian_root_probe="$out/libmeridian_root_probe.rlib" "$out/suite.rs" -o "$out/test-$opt"
  (cd "$wd"; "$out/test-$opt" --test-threads=1 --nocapture)
done
