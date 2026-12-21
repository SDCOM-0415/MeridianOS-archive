#!/usr/bin/env python3
"""Run the actual workflow shell against disposable Git repositories."""
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

yaml = Path(sys.argv[1]).read_text()
assert re.search(r"^    branches: \[main\]$", yaml, re.M)
assert re.search(r"^    if: github.ref == 'refs/heads/main'$", yaml, re.M)
assert "persist-credentials: false" in yaml
block = yaml.split("        run: |\n", 1)[1]
script = "\n".join(line[10:] if line else "" for line in block.splitlines())
script += "\n"
subprocess.run(["bash", "-n"], input=script, text=True, check=True)
try:
    import yaml as pyyaml
except ImportError:
    print("PyYAML unavailable; runner shell and workflow routing assertions still checked")
else:
    doc = pyyaml.load(yaml, Loader=pyyaml.BaseLoader)
    assert doc["on"]["push"]["branches"] == ["main"]
    assert doc["jobs"]["sync"]["steps"][-1]["run"] == script
    print("PASS YAML parse and exact extracted shell match")

real_git = shutil.which("git")
assert real_git
def git(cwd, *argv, check=True):
    return subprocess.run([real_git, "-C", str(cwd), *argv], check=check,
                          capture_output=True, text=True).stdout.strip()

with tempfile.TemporaryDirectory() as td:
    root = Path(td)
    source = root / "github"
    source.mkdir()
    git(source, "init", "-b", "main")
    git(source, "config", "user.name", "Mirror Test")
    git(source, "config", "user.email", "nobody@example.invalid")
    git(source, "commit", "--allow-empty", "-m", "base")
    base = git(source, "rev-parse", "HEAD")
    git(source, "commit", "--allow-empty", "-m", "current")
    current = git(source, "rev-parse", "HEAD")
    git(source, "branch", "fixture-base", base)
    git(source, "switch", "--detach", base)
    git(source, "commit", "--allow-empty", "-m", "different history")
    diverged = git(source, "rev-parse", "HEAD")
    git(source, "branch", "fixture-diverged", diverged)
    git(source, "switch", "--detach", current)
    git(source, "commit", "--allow-empty", "-m", "remote ahead")
    ahead = git(source, "rev-parse", "HEAD")
    git(source, "branch", "fixture-ahead", ahead)
    git(source, "switch", "--detach", current)

    bin_dir = root / "bin"
    bin_dir.mkdir()
    wrapper = bin_dir / "git"
    wrapper.write_text("""#!/bin/bash
set -euo pipefail
subcommand=$1
if [ "$subcommand" = -c ]; then subcommand=$3; fi
printf '%s\\n' "$subcommand" >> "$TRACE"
case "$FAULT:$subcommand" in
  ls:ls-remote) echo 'simulated authentication or transport failure' >&2; exit 128 ;;
  fetch:fetch) echo 'simulated fetch failure' >&2; exit 128 ;;
  race:push) "$REAL_GIT" push --quiet "$CNB_REMOTE" fixture-diverged:refs/heads/main ;;
esac
exec "$REAL_GIT" "$@"
""")
    wrapper.chmod(0o700)

    def scenario(label, initial, expected, want_success, pushes, fault="", missing=False, other=False):
        remote = root / label
        remote.mkdir()
        git(remote, "init", "--bare", "-b", "main")
        if other:
            git(source, "push", str(remote), "fixture-base:refs/heads/other")
        if initial:
            git(source, "push", str(remote), f"{initial}:refs/heads/main")
        runner = root / f"{label}-runner"
        runner.mkdir()
        trace = runner / "trace"
        p = subprocess.run(["bash", "-c", script], cwd=source, capture_output=True, text=True,
                           env={**os.environ, "PATH": f"{bin_dir}:{os.environ['PATH']}",
                                "CNB_REMOTE": str(remote), "CNB_GIT_TOKEN": "" if missing else "fixture-only",
                                "RUNNER_TEMP": str(runner), "REAL_GIT": real_git,
                                "TRACE": str(trace), "FAULT": fault})
        log = trace.read_text().splitlines() if trace.exists() else []
        live = git(remote, "rev-parse", "--verify", "refs/heads/main", check=False)
        assert (p.returncode == 0) == want_success, (label, p.stdout, p.stderr)
        assert live == expected and log.count("push") == pushes, (label, live, expected, log)
        assert not list(runner.glob("cnb-askpass.*"))
        print(f"PASS {label}: exit={p.returncode}; push calls={pushes}; remote ref verified")
        for line in (p.stdout + p.stderr).splitlines():
            print("  " + line.replace(str(root), "<fixture>"))

    scenario("first-main", None, current, True, 1, other=True)
    scenario("equal", current, current, True, 0)
    scenario("fast-forward", base, current, True, 1)
    scenario("diverged", diverged, diverged, False, 0)
    scenario("remote-ahead", ahead, ahead, False, 0)
    scenario("probe-failure", base, base, False, 0, fault="ls")
    scenario("fetch-failure", base, base, False, 0, fault="fetch")
    scenario("concurrent-branch-creation", None, diverged, False, 1, fault="race")
    scenario("missing-secret", base, base, False, 0, missing=True)

print("All 9 cases passed; no real CNB credentials, remote, tags or workflows used.")
