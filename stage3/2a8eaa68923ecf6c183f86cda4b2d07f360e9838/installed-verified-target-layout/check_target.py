#!/usr/bin/env python3
"""Fixed public schema only. Never run either deployment tool or load any build pins."""
import os
from pathlib import Path
from subprocess import PIPE, check_call, check_output, run as invoke
from tempfile import TemporaryDirectory

if not __debug__:
    raise SystemExit("run without -O")
src = Path("src/resources")
tool = (src / "install_bundle.rs").read_text()
package = (src / "system_package.rs").read_text()
base = "f74d1fe8c230642117aabee1e19fc9e230db6136"

def original(name):
    return check_output(["git", "show", f"{base}:{src}/{name}"]).decode()

# Only the opt-in suffix and the final output arm may differ in the driver.
before = original("install_bundle.rs")
switch = "    let (action, system) = match args {"
end = "        Action::Check | Action::Verify(_) => Ok(()),"
start = "    // Keep one extra argument"
old_args = before[before.index("    let args: Vec<_>"):before.index("        [cmd] if cmd")]
unchanged = tool[:tool.index(start)] + old_args + tool[tool.index("        [cmd] if cmd"):]
arm = unchanged.index("        #[cfg(mrd_pinned_programs)]\n        Action::Verify(_) if show_layout")
assert unchanged[:arm] + unchanged[unchanged.index(end):] == before
assert package.startswith(original("system_package.rs") + "\n//")
assert (src / "system_manifest.rs").read_text() == original("system_manifest.rs")
run = tool[tool.index("fn run()"):]
pos = [run.index(s) for s in ["expected.encode()", "verify_sealed(", 'verify_artifact("early.img"',
       "system_package::check(&expected)?;", "Action::Verify(_) if show_layout",
       "system_package::target_layout(expected.home.is_some())?", "io::stdout().lock()",
       "out.write_all(&rows)?;", "out.flush()"]]
assert pos == sorted(pos)
doc = Path("docs/installed-system.md").read_text()
assert doc.count("\n### 生成与复核\n") == 1 and "[全新目标](#生成与复核)" in doc
print("base checks retained; guarded output follows sealed, early and complete system checks; doc anchor OK")

args_code = tool[tool.index("    let args: Vec<_>"):tool.index(switch)]
layout = package[package.index("#[cfg(mrd_pinned_programs)]\npub(super) fn target_layout"):]
# Isolate the exact opt-in argument recognizer. No field, plan or receipt parsing.
suffix = """use std::env;
fn main() {
""" + args_code + """
    #[cfg(not(mrd_pinned_programs))]
    print!("{}", args.len());
    #[cfg(mrd_pinned_programs)]
    print!("{} {}", args.len(), u8::from(show_layout));
}
"""
# Exercise the same output statements in isolation, including a broken pipe.
writer = run[run.index("let mut out = io::stdout().lock();"):run.index("out.flush()")+len("out.flush()")]
# Compile the pure formatter against the committed MRDSYS table.
projection = r"""
use std::io::{self, Write};
mod system_package {
    use std::io;
    use meridian_installed_root::system_manifest::{LAYOUT, MANIFEST_MODE, MANIFEST_PATH};
""" + layout + r"""
}
fn emit(rows: Vec<u8>) -> io::Result<()> {
""" + writer + r"""
}
fn main() -> io::Result<()> {
    for separate in [false, true] {
        let rows = system_package::target_layout(separate)?;
        for _ in 0..16 { assert_eq!(rows, system_package::target_layout(separate)?); }
        emit(rows)?;
        io::stdout().lock().write_all(&[0])?;
    }
    io::stdout().flush()
}
"""

# Independent reference, not generated from the formatter.
fixed = """dir 0755 .
dir 0755 bin
file 0555 bin/mrdsh
dir 0755 etc
dir 0755 etc/meridian
file 0644 etc/meridian/defaults.conf
dir 0755 sbin
file 0555 sbin/deviced
file 0555 sbin/init
file 0555 sbin/logind
file 0555 sbin/mountd
dir 0755 usr
dir 0755 usr/share
dir 0755 usr/share/meridian
file 0444 usr/share/meridian/LICENSE
file 0444 usr/share/meridian/MERIDIAN.RSC
file 0444 usr/share/meridian/system.manifest""".splitlines()

def expected(command, separate):
    roots = fixed + (["file 0555 bin/mrdargs"] if command else []) + ["dir 0755 home", "dir 0700 root"]
    rows = [f"MRD-TARGET-LAYOUT 1 HOME={int(separate)} ROOT={19+int(command)}"]
    if separate:
        rows.append("HOME dir 0755 .")
    rows.extend("ROOT " + row for row in roots)
    return ("\n".join(rows).replace(" ", "\t") + "\n").encode("ascii")

def frame(data):
    lines = data.split(b"\n")
    if not lines or lines.pop() != b"" or not lines:
        return False
    for command in (False, True):
        for separate in (False, True):
            if len(lines) != 20 + int(command) + int(separate):
                continue
            if data == expected(command, separate):
                return True
    return False

strict = ["--cfg", "mrd_pinned_programs"]
flag = b"--target-layout"
request = (b"verify-system", b"BYTES", b"SHA256", flag)
cases = {request[:n] for n in range(5)}
for cmd in (b"verify-system", b"verify", b"check-system", b"check", b"manifest", b"seal", b"pack", b"\xff"):
    for opt in (flag, b"--target-layout=", b"--Target-layout", b"", b"\xff"):
        cases.add((cmd, *request[1:3], opt))
    for n in range(5):
        cases.add((cmd, *request[1:3], flag, *([flag] * n)))
    cases.add((cmd, flag))
    cases.add((flag, cmd, *request[1:3]))
    cases.add((cmd, flag, *request[1:3]))

rust = ["rustc", "--edition=2021", "-D", "warnings"]
print(check_output(["rustc", "-V"]).decode().strip())
with TemporaryDirectory() as tmp:
    work = Path(tmp)
    lib = work/"libmeridian_installed_root.rlib"
    link = ["--extern", f"meridian_installed_root={lib}"]
    check_call([*rust, "--crate-type=rlib", "--crate-name", "meridian_installed_root",
                "--cfg", "mrd_system_manifest_v1", src/"installed_root.rs", "-o", lib])
    check_call([*rust, *link, src/"install_bundle.rs", "-o", work/"generic"])
    print("generic host tool linked, not invoked")
    (work/"suffix.rs").write_text(suffix)
    (work/"projection.rs").write_text(projection)
    for pinned in (False, True):
        check_call([*rust, *(strict if pinned else []), work/"suffix.rs", "-o", work/"suffix"])
        for case in sorted(cases):
            selected = pinned and case == request
            size = 3 if selected else min(len(case), 5)
            want = f"{size} {int(selected)}" if pinned else str(size)
            assert check_output([work/"suffix", *case]) == want.encode(), case
        print(f"isolated suffix filter pinned={int(pinned)} cases={len(cases)} selected={int(pinned)}")
    distinct, prefixes = set(), 0
    for command in (False, True):
        cfg = ["--cfg", "os_installed_command"] if command else []
        for opt in (0, 2):
            check_call([*rust, *strict, *cfg, *link, "-C", f"opt-level={opt}", work/"projection.rs",
                        "-o", work/"projection"])
            a, b, tail = check_output([work/"projection"]).split(b"\0")
            assert not tail
            for separate, data in enumerate((a, b)):
                assert data == expected(command, separate) and frame(data)
                assert not any(frame(data[:n]) for n in range(len(data)))
                assert not frame(data + b"\n") and not frame(data + b"ROOT\tdir\t0700\troot\n")
                if separate:
                    assert not frame(data.replace(b"HOME\tdir\t0755\t.\n", b""))
                distinct.add(data)
                prefixes += len(data)
            reader, writer_fd = os.pipe()
            os.close(reader)
            with os.fdopen(writer_fd, "wb") as out:
                broken = invoke([work/"projection"], stdout=out, stderr=PIPE)
            assert broken.returncode > 0 and b"BrokenPipe" in broken.stderr
            print(f"pure formatter command={int(command)} opt={opt}: A={len(a)} B={len(b)} bytes; exact x17; EPIPE rejected")
    assert len(distinct) == 4
    print(f"independent test oracle rejects {prefixes} strict prefixes, extra rows, B without HOME")
print("PASS host-only; NO strict deployment build, authorization, verifier run, media, target filesystem or boot")
