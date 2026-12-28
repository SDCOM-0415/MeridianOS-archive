import os
import re
import subprocess
import tempfile
from pathlib import Path
import qemu

BUILD = Path(os.environ["MRD_FX_BUILD"]).resolve()
OUT = Path(os.environ["MRD_FX_OUT"]).resolve()
OUT.mkdir(exist_ok=True)
LINE = r"^NATIVE: clock pid=([1-9]\d*) timer=(\d+) resumed=(\d+) preempted=(\d+) calls=(\d+) reason=(\d+) elapsed=(\d+) fx=(\w+) fx-switches=(\d+) fx-peer=(\d+)$"
for firmware in ("uefi", "bios"):
    with tempfile.TemporaryDirectory(prefix="mrd-clock-fx-") as tmp:
        work = Path(tmp)
        cmd = qemu.arguments(BUILD, work, "tcg", firmware)
        serial = OUT / (firmware + "-serial.log")
        kernel = OUT / (firmware + "-kernel.log")
        serial.write_bytes(b"")
        kernel.write_bytes(b"")
        cmd += ["-S", "-display", "none", "-serial", f"file:{serial}",
                "-serial", f"file:{kernel}", "-qmp", "stdio"]
        with (OUT / (firmware + "-qmp.log")).open("w") as trace, \
             (OUT / (firmware + "-stderr.log")).open("wb") as err, \
             subprocess.Popen(cmd, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=err) as p:
            try:
                stream = qemu.QMP(p, trace)
                assert "QMP" in stream.read()
                qemu.qmp_command(stream, "qmp_capabilities")
                assert qemu.qmp_command(stream, "query-kvm")["enabled"] is False
                qemu.qmp_command(stream, "cont")
                for phase in ("cold", "reset"):
                    offset = len(serial.read_text(errors="replace")) if phase == "reset" else 0
                    if phase == "reset":
                        qemu.qmp_command(stream, "system_reset")
                    qemu.expect_boot(serial, p, firmware, after=offset)
                    snapshot = serial.read_text(errors="replace")[offset:]
                    rows = re.findall(LINE, snapshot, flags=re.M)
                    assert len(rows) == 2, snapshot[-6000:]
                    peers = {}
                    for pid, timer, resumed, preempted, calls, reason, elapsed, fx, switches, peer in rows:
                        assert pid not in peers and pid != peer and fx == "checked", rows
                        assert int(reason) == 257 and int(elapsed) >= 8 and int(calls) >= 5, rows
                        assert int(resumed) == int(timer) >= int(preempted) >= int(switches) > 0, rows
                        peers[pid] = peer
                    assert all(peers.get(peer) == pid for pid, peer in peers.items()), rows
                    assert not re.search(r"NATIVE: clock (?:slot|late|timeout)|NATIVE: clock pid=.* wait=", snapshot)
                    name = f"{firmware}-{phase}"
                    qemu.qmp_command(stream, "screendump", {"filename": str(OUT / (name + ".ppm"))})
                    for line in snapshot.splitlines():
                        if re.fullmatch(LINE, line):
                            print(f"{firmware.upper()} {phase} PASS: {line}", flush=True)
            finally:
                p.terminate()
                try:
                    p.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    p.kill()
                    p.wait(timeout=5)
        qemu.checked_test_image(work / qemu.TEST_DISK)
