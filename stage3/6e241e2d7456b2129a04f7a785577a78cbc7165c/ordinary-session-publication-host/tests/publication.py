#!/usr/bin/env python3
"""Host-only 6e241e2 audit. No target, issuer, device or real login path."""
from pathlib import Path
import subprocess as sp, tempfile

base = "6e241e2d7456b2129a04f7a785577a78cbc7165c"
def git(*args):
    return sp.check_output(["git", *args], text=True).strip()

if git("rev-parse", "HEAD") != base or git("status", "--porcelain", "--untracked-files=no"):
    raise SystemExit("Use a clean checkout of " + base)
refs = git("grep", "-nE",
           r"\b(os_process_boot_credentials_v1|os_process_login_source_v1|os_console_vault_v1)\b|Service::open_installed\(",
           "--", "*.c", "*.rs", "*.cpp", "*.cc", "*.S").splitlines()
assert len(refs) == 4 and all("pub " in row and " fn " in row for row in refs[:3])
assert "Service::open_installed(None, entry.tick_hz)" in refs[3]
print("base", base, "tree", git("rev-parse", "HEAD^{tree}"))
print("C/Rust/asm direct references: credentials, session issuer and vault definitions only; native logind passes None")
def lines(file, a, b):
    text = Path("src/kernel", file).read_text().splitlines(keepends=True)
    return "".join(text[a - 1:b])
source = Path(__file__).with_name("fixture.rs.in").read_text()
for name, file, start, stop in (
    ("FIXED", "installed_session.rs", 23, 26),
    ("STATE_REVOKE", "installed_session.rs", 107, 128),
    ("SOURCE", "installed_session.rs", 131, 177),
    ("OPEN_END", "installed_session.rs", 321, 339),
    ("PUBLISH", "installed_session.rs", 344, 417),
    ("REAP", "native_sessions.rs", 106, 132),
    ("CLEANUP", "native_session_pty.rs", 117, 124),
    ("REFRESH", "native_session_pty.rs", 129, 149)):
    assert source.count("@" + name + "@") == 1
    source = source.replace("@" + name + "@", lines(file, start, stop))
scheduler = lines("scheduler.c", 722, 735)
assert "if (commit) publish(&initial_group, t);" in scheduler and "else discard_locked(t, NULL);" in scheduler
assert "finish_installed(commit);" in scheduler
assert "release: Option<unsafe extern \"C\" fn(*const Claim)>" in lines("installed_session.rs", 43, 49)
assert "r.reason = NATIVE_EXITED;" in lines("process_native.rs", 289, 295)
assert "const NATIVE_EXITED: u32 = 0x101" in lines("process_native.rs", 27, 27)
assert "const NO_RETURN: u32 = 2" in lines("process.rs", 54, 54)
collector = lines("process.rs", 484, 520)
assert collector.index("native_sessions::pty::poll") < collector.index("os_scheduler_process_collect_v1") < collector.index("s.sessions.detach")
print("scheduler, exit markers, PTY poll before detach, Claim-only release: source checked, not executed")
with tempfile.TemporaryDirectory(prefix="mrd-ordinary-revoke-") as d:
    tmp = Path(d)
    (tmp / "fixture.rs").write_text(source)
    for opt in ("2", "z"):
        common = ["rustc", "--edition=2021", "-Dwarnings", "-Cpanic=abort",
                  "-Copt-level=" + opt, "-Ccodegen-units=1"]
        deps = []
        for lib in ("first_account", "logind"):
            out = tmp / ("lib" + lib + ".rlib")
            sp.run([*common, "--crate-name", lib, "--crate-type=rlib", *deps,
                    f"src/user/{lib}/lib.rs", "-o", out], check=True)
            deps += ["--extern", f"{lib}={out}"]
        sp.run([*common, *deps, "-L", f"dependency={d}", "--cfg", "os_native_streams",
                "--cfg", "os_installed_init", tmp / "fixture.rs", "-o", tmp / "check"], check=True)
        print("host rust opt-level=" + opt, flush=True)
        sp.run([tmp / "check"], check=True)
