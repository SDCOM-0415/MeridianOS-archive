"""Unsealed triage only. Never creates, accepts, or reads a deployment plan."""
import hashlib
import pathlib
import stat
import subprocess
import sys

if not __debug__:
    raise SystemExit("do not turn off assertions")
out = pathlib.Path(sys.argv[1])
flags = sys.argv[2:]
files = [
    ("kernel", "build/installed-root/kernel.base"),
    ("early", "build/early.img"),
    ("shell", "build/native-mrdsh/mrdsh"),
    ("defaults", "src/resources/defaults.conf"),
    ("device", "build/native-deviced/deviced"),
    ("init", "build/native-init/init"),
    ("login", "build/native-logind/logind"),
    ("mount", "build/native-mountd/mountd"),
    ("license", "LICENSE"),
    ("tty", "build/live-resources/MERIDIAN.RSC"),
    ("strict-tool", "build/installed-root/mrd-installed-programs")
]
print("UNAPPROVED HOST-ONLY INVENTORY; NOT A PLAN OR RECEIPT")
for role, name in files:
    path = pathlib.Path(name)
    stat0 = path.lstat()
    assert stat.S_ISREG(stat0.st_mode) and stat0.st_nlink == 1
    assert 0 < stat0.st_size <= (32*1024*1024 if role in ("kernel","strict-tool") else (1024 if role=="defaults" else 65536))
    data = path.read_bytes()
    assert len(data) == stat0.st_size and stat0[:7] == path.lstat()[:7] and stat0.st_ctime_ns == path.lstat().st_ctime_ns
    print(f"| {role} | {len(data)} | {hashlib.sha256(data).hexdigest()} |")
strict = pathlib.Path(files[-1][1]).resolve()
empty = out / "empty"
empty.mkdir(mode=0o700)
def deny(description,cmd,needle,cwd=None,data=b""):
    p = subprocess.run(cmd,cwd=cwd,input=data,capture_output=True,timeout=15)
    assert p.returncode != 0 and needle in p.stderr, (description,p.returncode,p.stderr)
    assert not list(empty.iterdir()), "test wrote into private receive folder"
    print("refused:",description,"rc",p.returncode,needle.decode("ascii"))

deny("missing system plan",[strict, "manifest"], b"invalid system plan syntax",empty)
deny("incomplete system plan",[strict, "manifest"], b"invalid system plan syntax",empty,b"MRDSYS 1 dev\n")
deny("missing deployment plan",[strict, "check-system"], b"invalid deployment plan syntax",empty)
deny("incomplete deployment plan",[strict,"check-system"],b"invalid deployment plan syntax",empty,b"MRDROOT 1 dev\n")
deny("no receipt",[strict,"verify-system"],b"usage: mrd-installed-programs",empty)
deny("invalid receipt",[strict,"verify-system","0",""],b"usage: mrd-installed-programs",empty)
deny("missing PS/2 target",["make","-n",*flags,"INSTALLED_PS2=1","installed-root-programs"],b"pass the pre-approved MRD_PS2_TARGET")
deny("absent authority for trace",["make","-n",*flags,"INSTALLED_AUTHORITY=0","installed-root-programs"],b"INSTALLED_MOUNT_TRACE=1 requires INSTALLED_AUTHORITY=1")
deny("absent authority for login-files",["make","-n",*flags,"INSTALLED_MOUNT_TRACE=0","INSTALLED_AUTHORITY=0","installed-root-programs"],b"INSTALLED_LOGIN_FILES=1 requires INSTALLED_AUTHORITY=1")
print("9 refusals; no output files in isolated receive directory")
