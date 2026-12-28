#!/usr/bin/env python3
"""Compile and run only an isolated host timing projection, never guest binaries."""
import subprocess, sys, tempfile, re
from pathlib import Path

if not __debug__:
    sys.exit("Run with Python assertions enabled")
base = "c5b4e1b4ffb6e1016bae0a74c603a7f40354c278"
here = Path(__file__).resolve().parent
src = Path(sys.argv[1]).resolve()
def git(*args):
    return subprocess.check_output(["git", "-C", src, *args], text=True).strip()
if git("rev-parse", "HEAD") != base or git("status","--porcelain","--untracked-files=no"):
    sys.exit("Use a clean checkout at " + base)
print("source",base,git("rev-parse","HEAD^{tree}"),flush=True)
io = "src/kernel/installed_child_io.rs"
broker = "src/kernel/installed_storage_broker.rs"
proc = "src/kernel/process.rs"
def cut(file,*pairs):
    lines=(src/file).read_text().splitlines()
    return "\n".join("\n".join(lines[a-1:b]) for a,b in pairs)
parts = {
    "PACKET": cut(io,(13,13),(28,33)),
    "TICKET": cut(io,(79,89)),
    "GUARD": cut(proc,(216,228),(236,241)),
    "SELECT_REPLY": cut(io,(208,212)),
    "PENDING_CLOCK": cut(io,(104,109)),
    "PENDING": cut(io,(215,244)),
    "ERROR_RESULT": cut(io,(123,123)),
    "WAKE_REVISIT": cut(io,(268,292)),
    "COMPLETE_POLL": cut(io,(341,384)),
    "BINDING": cut(io,(387,388)),
    "ADMISSION": cut(io,(393,398)),
    "SERIAL": cut(io,(404,405)),
    "WIRE_TIME": cut(io,(411,411),(413,415)),
    "ENQUEUE": cut(io,(416,425)),
    "PARK": cut(io,(426,436)),
    "BROKER_CLOCK": cut(broker,(273,273)),
    "SELECT": cut(io,(303,328)),
    "REVISIT": cut(io,(333,338)),
}
lens=(here/"lens.rs.in").read_text()
for name,code in parts.items():
    tag = "@@"+name+"@@"
    assert lens.count(tag)==1
    lens=lens.replace(tag,code)
assert not re.search(r"@@[A-Z_]+@@",lens)
for reg in ("os_process_boot_credentials_v1", "os_console_vault_v1", "os_process_login_source_v1"):
    matches=git("grep","-n","-w",reg,"--","src").splitlines()
    assert sum(".rs:" in m for m in matches)==1 and all(".h:" in m or "fn "+reg+"(" in m for m in matches), matches
    print("no registration call",reg,flush=True)
assert "Service::open_installed(None," in (src/"src/user/logind/native.rs").read_text()
# Static branch accounting, NOT a timing measurement or an authority.
# A leg is (number of Book::current calls, number of intact() calls).
def tally():
    def r(name, lo, hi):
        return cut("src/kernel/"+name+".rs",(lo,hi))
    def occurrences(text, token, expected):
        actual = text.count(token)
        assert actual == expected, (token,actual,expected)
        return actual
    a, c, p, u, n = "installed_authority","installed_children","process_init","user_space","process_native"
    assert "COUNT: usize = 20" in r(p,21,21)
    slots=20*occurrences(r(p,87,89),"self.slot?(",1)
    ends=occurrences(r(p,78,103),"current()",2)
    occurrences(r(a,279,286),"b.current()",2)  # current + each slot
    assert "b.job(n)" in r(a,310,313)
    worker=occurrences(r(a,164,173),"self.current()",1)
    assert "group.init.held()" in r(a,154,162) and "group.security.current()" in r(a,154,162)
    assert "os_user_space_installed_live_v1(" in r(a,67,75)
    assert "os_user_space_installed_live_v1(" in r(c,167,179)
    assert "slot.map.intact()" in r(u,384,391) and "slot.map.intact()" in r(u,137,158)
    assert "os_user_space_installed_live_v1(" in r(u,398,416)
    assert "s.find(handle" in r(u,422,427)
    assert "m.matches(" in r(c,152,165) and "current(grant.role)" in r(c,191,204)
    assert "live(g.store(),n)" in r(c,207,211)
    # n=0 only. Each completed live() holds the published init task
    # once per Book::current plus one parent map, mapped(), worker held().
    books=slots+ends+worker
    maps=books+occurrences(r(c,152,165),"os_user_space_installed_live_v1(",1)
    maps+=occurrences(r(c,191,204),"mapped(s,grant)",1)+occurrences(r(a,164,173),"j.task.held()",1)
    # Two active()s, one additional dispatch current(), two native-turn finds.
    active=occurrences(r(n,199,205)+r(n,385,387),"children::active(",2)
    w=active*occurrences(r(c,207,211),"process_native::current(",1)
    w+=occurrences(r(n,177,181),"current(&mut g)",1)+occurrences(r(u,436,463),"store.find(",2)
    entry=occurrences(cut(io,(467,472),(386,399)),"live(g.store(),n)",2)
    current=occurrences(cut(io,(467,472)),"mapped(g.store(),grant)",1)
    # Cross-check marker positions and multiplicity in the ordinary first READ path.
    assert "live(&mut *crate::BSP" in cut(io,(64,69))
    assert "live(s,self.n)" in cut(io,(91,93)) and "mapped(s,g)" in cut(io,(95,99))
    assert "trace::checked" in cut(io,(104,109)) and "self.output" in cut(io,(110,110))
    assert "self.output" in cut(io,(139,139)) and ".check(s)" in cut(io,(239,239))
    assert "live(a.lease.role)" in cut(broker,(210,215))
    path=cut(broker,(344,410))
    for token in ("self.refresh(", "pending()", "live(", "self.check("):
        occurrences(path,token,2)
    assert path.index("pending()") < path.index("self.check(") < path.index("view.sample(") < path.rindex("pending()")
    assert "os_ticks()" not in cut(broker,(245,255))
    assert "r.deadline" in cut(broker,(273,273))
    # Basic arithmetic for the direct successful/timeout branches; no
    # extra provider work, unrelated turns or checks by sleeping peers.
    def report(tag,lives,extra):
        print("static",tag,"Book.current",lives*books,"Map.intact",lives*maps+extra,flush=True)
    g=active
    start=g+entry
    extra=w+current
    assert (books,maps,start,extra)==(23,26,4,6)
    report("admit",start,extra)
    for name,refresh in (("BIND",0),("READ",1)):
        # One refresh per attached role; x.check then output + broker live.
        first=start+refresh+1
        report(name+"/pending1",first,extra+1)
        report(name+"/before-sample",first+1,extra+2)
        if refresh: report(name+"/timeout5-return",first+2,extra+4)
        second=first+1+refresh+1
        report(name+"/pending2",second,extra+3)
        if refresh: report(name+"/timeout8-return",second+2,extra+6)
        # Second output/approval, deadline-less finish + successful copy.
        final=second+2
        report(name+"/reply9",final,extra+7)
        # READ alone has a post-read zero STOP poll: no queued message
        # -> AGAIN at first approval, then finish, no data copy.
        stop=start+1+1+1+1 if refresh else 0
        stop_extra=extra+2+2 if refresh else 0
        report(name+"/next-ticks",final+stop+g,extra+7+stop_extra+w)
tally()

with tempfile.TemporaryDirectory(prefix="timing-") as d:
    root = Path(d)
    (root/"lens.rs").write_text(lens)
    (root/"wire.rs").write_bytes((src/"sdk/rust/native_v1.rs").read_bytes())
    (root/"trace.rs").write_bytes((src/"src/kernel/installed_mount_trace.rs").read_bytes())
    def run(*cmd):
        subprocess.run(cmd,cwd=d,check=True,timeout=120)
    for cc,opt,ropt,instrument in (("gcc","-O2","2",["-fsanitize=undefined","-fno-sanitize-recover=all"]),
                                  ("clang","-Oz","z",[])):
        print(cc,opt, "UBSan" if instrument else "plain", "rustc",ropt,flush=True)
        rust = ["rustc","--edition=2021","--crate-type=lib","--emit=obj","-Cpanic=abort",
                "-Coverflow-checks=yes","-Copt-level="+ropt,"-Crelocation-model=pic"]
        run(*rust,src/"src/kernel/sched_policy.rs","-o","policy.o")
        run("rustc","--edition=2021","--crate-type=staticlib","-Cpanic=abort",
            "-Coverflow-checks=yes","-Copt-level="+ropt,"--cfg","os_installed_mount_trace",
            "lens.rs","-o","liblens.a")
        defs=["-DOS_"+flag+"=1" for flag in ("PROCESS_TASKS","NATIVE_CONTEXT","NATIVE_GATE",
                                               "SERVICE_TASKS","INSTALLED_FIRST","INSTALLED_MOUNT_TRACE")]
        run(cc,opt,*instrument,"-std=c17","-Wall","-Wextra","-Werror","-ffunction-sections",
            "-fdata-sections","-Wl,--gc-sections","-I",src/"include","-I",src/"sdk/include",
            "-I",src/"src/kernel","-I",src/"src/user/storage_services",*defs,here/"host.c",
            src/"src/kernel/scheduler.c",src/"src/user/storage_services/mountd.c",
            src/"sdk/src/bytes.c",src/"sdk/src/start_data.c","policy.o","liblens.a",
            "-lpthread","-lm","-ldl","-o","test")
        run("./test")
