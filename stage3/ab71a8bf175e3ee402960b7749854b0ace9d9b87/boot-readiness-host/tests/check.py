#!/usr/bin/env python3
"""Stage 3A boot diagnostics only; no boot media, registration, or successful launch."""
from pathlib import Path
import subprocess as sp
import tempfile

root = Path.cwd()
here = Path(__file__).resolve().parent
base = "ab71a8bf175e3ee402960b7749854b0ace9d9b87"
def git(*args):
    return sp.check_output(["git", *args], text=True).strip()

if not __debug__ or git("rev-parse", "HEAD") != base or git("status", "--porcelain"):
    raise SystemExit("Normal Python and clean checkout of " + base + " required.")
print("base", base, "tree", git("rev-parse", "HEAD^{tree}"), flush=True)
refs = git("grep", "-nE", r"\b(os_process_boot_credentials_v1|os_process_login_source_v1|os_console_vault_v1)\b",
           "--", "*.c", "*.rs", "*.cpp", "*.cc", "*.S").splitlines()
assert len(refs) == 3 and all("pub " in row and " fn " in row for row in refs)
def order(file, *items):
    s = Path("src", file).read_text()
    pos = 0
    for item in items:
        pos = s.index(item, pos) + len(item)

order("boot/installed/main.c", "os_process_boot_terminal_v1(tty)", "os_process_boot_authority_v1()",
      "static bool start_init", "os_process_installed_init_v1()", "os_process_boot_supervise_v1()",
      "os_process_boot_revoke_v1()", "return false;", "init task scheduled",
      "while (!os_process_installed_drained_v1())", "if (result.reason != OS_PROCESS_NATIVE_EXITED || result.value)",
      "os_installed_mount_failure_v1()")
order("kernel/protected_console.rs", "fn os_console_hold_v1", "s.device?", "s.vault?", "d.hold?(terminal)")
order("kernel/installed_providers.rs", "fn acquire(", "book.terminal.ok_or(NO_CONSOLE)?",
      "if terminal == 0 { return Err(NO_CONSOLE); }", "if !s.connected() { return Err(NO_CONSOLE); }",
      "book.credentials.ok_or(NO_CREDENTIALS)?", "if !s.current() { return Err(NO_CREDENTIALS); }")
order("kernel/installed_authority.rs", "const NO_CONSOLE: u32 = 1;", "const NO_CREDENTIALS: u32 = 2;",
      "let security = Security::acquire", "match b.open(owner,epoch)", "Err(code) => { b.status = code;",
      "fn release(owner", "if b.group.as_ref().is_some_and")
order("kernel/installed_supervisor.rs", "fn supervise(", "if !guard.supervisor { return ABSENT; }",
      "if b.group.is_none() { return b.status; }")
order("kernel/process_init.rs", "fn prepare(", "if !source.reserve.ok_or(IDENTITY)?(owner, epoch)",
      "return Err(IDENTITY)")
order("kernel/log.c", "os_log_handoff_scanout_v1", "os_text_hide(&diagnostic);", "else os_serial_putchar(ch);")
order("user/logind/native.rs", "Service::open_installed(None, entry.tick_hz).map_err(|_| PROVIDER)?")
order("user/init/init.c", "static uint32_t launch", "status = receive(b->ready_recv, end",
      "if (status == MERIDIAN_NATIVE_CANCELLED_V1) return MRD_INIT_CANCELLED;",
      "return status ? MRD_INIT_READY", "static uint32_t drain", "return MRD_INIT_UNREAPED;")
print("source order: pre-init refusal vs post-drain trace; no credential, vault or session registration calls", flush=True)

with tempfile.TemporaryDirectory(prefix="mrd-readiness-") as d:
    t = Path(d)
    (t / "os_build_version.h").write_text('#define OS_BUILD_VERSION "host-only"\n')
    (t / "src").symlink_to(root / "src")
    (t / "sdk").symlink_to(root / "sdk")
    (t / "probe.rs").write_text((here / "probe.rs").read_text())
    for cc, opt in [("gcc", "2"), ("clang", "z")]:
        rust = ["rustc", "--edition=2021", "-Dwarnings", "-Cpanic=abort",
                "-Copt-level=" + opt, "-Ccodegen-units=1", "-L", "dependency=" + d]
        for crate, rel in [("first_account", "first_account/lib.rs"), ("logind", "logind/lib.rs"),
                           ("native_logind", "logind/native.rs")]:
            lib = t / ("lib" + crate + ".rlib")
            sp.run([*rust, "--crate-type=rlib", "--crate-name", crate, "src/user/" + rel, "-o", lib], check=True)
            rust.extend(["--extern", f"{crate}={lib}"])
        sp.run([*rust, "--crate-type=staticlib", t / "probe.rs", "-o", t / "probe.a"], check=True)
        flags = ["-O2", "-fsanitize=undefined", "-fno-sanitize-recover=all"] if cc == "gcc" else ["-Oz"]
        for authority, protected, trace in [(0, 0, 0), (1, 0, 0), (1, 1, 0), (1, 1, 1)]:
            sp.run([cc, *flags, "-std=c17", "-Wall", "-Wextra", "-Werror", "-ffunction-sections",
                    "-fdata-sections", "-Wl,--gc-sections", "-I.", "-Iinclude", "-Isdk/include", "-I" + d,
                    "-DOS_EXT4_PROBE=1", "-DOS_INSTALLED_FIRST=1", "-DOS_NATIVE_GATE=1", "-DOS_SERVICE_TASKS=1",
                    f"-DOS_INSTALLED_AUTHORITY={authority}", f"-DOS_PROTECTED_CONSOLE={protected}",
                    f"-DOS_INSTALLED_MOUNT_TRACE={trace}", here / "boot.c", "src/kernel/log.c",
                    "sdk/src/bytes.c", "sdk/src/start_data.c", t / "probe.a", "-o", t / "host"], check=True)
            print(f"{cc} rust={opt} authority={authority} protected={protected} trace={trace}", flush=True)
            sp.run([t / "host"], check=True)
            if trace:
                for scenario in range(7):
                    sp.run([t / "host", str(scenario)], check=True)
