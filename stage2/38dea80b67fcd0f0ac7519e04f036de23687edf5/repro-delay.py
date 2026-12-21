"""Exercise the real smoke harness while simulating host starvation at query-kvm."""
from pathlib import Path
import os
import signal
import sys
import threading
import time

sys.path.insert(0, sys.argv[1])
from scripts import qemu

original_write = qemu.QMP.write
restorers = []
target = sys.argv[4] if len(sys.argv) > 4 else "query-kvm"

def delayed_write(stream, payload, *args, **kwargs):
    if not restorers and payload.get("execute") == target:
        pid = stream.process.pid
        print(f"Inject a 6.5-second host-side QEMU scheduling pause at {target}", flush=True)
        os.kill(pid, signal.SIGSTOP)
        def resume():
            try:
                os.kill(pid, signal.SIGCONT)
            except ProcessLookupError:
                pass
        timer = threading.Timer(6.5, resume)
        timer.start()
        restorers.append(timer)
    return original_write(stream, payload, *args, **kwargs)

qemu.QMP.write = delayed_write
try:
    start = time.monotonic()
    qemu.main(["--build", sys.argv[2], "--firmware", sys.argv[3], "smoke"])
finally:
    print(f"Elapsed: {time.monotonic()-start:.3f}s", flush=True)
    for timer in restorers:
        timer.join()
