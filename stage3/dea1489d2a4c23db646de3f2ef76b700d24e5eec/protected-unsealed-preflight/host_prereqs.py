"""Read-only host triage; never executes formatter, opens a volume or supplies credentials."""
from pathlib import Path
import os
import stat
import sys

def main():
    fields = {}
    for line in Path("/proc/self/status").read_text().splitlines():
        key, _, value = line.partition(":")
        if key in ("Uid","Gid","CapInh","CapPrm","CapEff","CapAmb"):
            fields[key]=value.split()
    def same(key, owner):
        return owner != 0 and fields.get(key)==[str(owner)]*4
    ordinary = (same("Uid",os.getuid()) and same("Gid",os.getgid()) and
                all(int(fields.get(k,["1"])[0],16)==0 for k in ("CapInh","CapPrm","CapEff","CapAmb")))
    print("plain unprivileged caller:",ordinary)
    ready = ordinary
    for p in ("/usr/bin/sha256sum","/usr/sbin/mke2fs","/usr/sbin/debugfs","/usr/sbin/e2fsck","/etc/mke2fs.conf"):
        try:
            m = os.lstat(p)
        except OSError as e:
            print(p,type(e).__name__)
            ready = False
            continue
        regular = stat.S_ISREG(m.st_mode)
        trusted_owner = m.st_uid == 0
        mode_ok = m.st_mode & 0o6022 == 0
        print(p,"regular",regular,"owned-by-root",trusted_owner,"mode-acceptable",mode_ok)
        ready = ready and regular and trusted_owner and mode_ok
    print("static host prerequisites only:", "present" if ready else "missing")
    return 0 if ready else 1

if __name__ == "__main__":
    sys.exit(main())
