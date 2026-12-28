"""Build an inert host fixture against the selected offline rlibs. No login materials."""
from pathlib import Path
import argparse, hashlib, os, shutil, subprocess, tempfile
ap=argparse.ArgumentParser()
for name in ("dirs","command","login","carrier","fast"):
    ap.add_argument("--"+name,action="store_true")
a=ap.parse_args()
assert os.getuid() and not (a.carrier and a.fast)
build=Path("build").absolute()
dst=build/"installed-root"
src=Path("src/resources")
prefix=Path(os.environ.get("E2TOOLS","/"))
assert prefix.is_absolute()
q=Path(__file__).resolve().parent
with tempfile.TemporaryDirectory() as tmp:
    work=Path(tmp).resolve()
    resources=work/"resources"
    shutil.copytree(src,resources)
    shutil.copyfile(q/"fixture.rs",resources/"fixture.rs")
    with (resources/"root_image.rs").open("a") as f:
        f.write('\n#[cfg(test)] #[path="fixture.rs"] mod fixture;\n')
    env=dict(os.environ,E2TOOLS=str(prefix))
    paths={"KERNEL":dst/"kernel.base","EARLY":build/"early.img","DEFAULTS":src/"defaults.conf",
           "LICENSE":Path("LICENSE"),"TTY":build/"live-resources/MERIDIAN.RSC"}
    for n in ["mrdsh","deviced","init","logind","mountd"]+(["mrdargs"] if a.command else []):
        folder="native-"+n+("-command" if a.command and n=="mrdsh" else "")
        paths[n.upper()]=build/folder/n
    for name,path in paths.items():
        assert path.is_file() and not path.is_symlink()
        env["MERIDIAN_DEPLOYED_"+name+"_SHA256"]=hashlib.sha256(path.read_bytes()).hexdigest()
    env["MERIDIAN_DEPLOYED_VERSION"]=(build/"generated/os_build_version.h").read_text().split('"')[1]
    flags=["--edition=2021","--test","-Dwarnings","--cfg","mrd_offline_root","--cfg","mrd_pinned_programs"]
    if a.dirs: flags+=["--cfg","mrd_offline_dirs"]
    if a.command: flags+=["--cfg","os_installed_command"]
    if a.login: flags+=["--cfg","mrd_offline_login"]
    for dep in ["meridian_installed_root","meridian_elf","meridian_root_probe","meridian_gpt_probe"]:
        suffix=("_login" if a.login else "")+("_dirs" if a.dirs else "") if dep=="meridian_root_probe" else ""
        flags+=["--extern",f"{dep}={dst}/lib{dep}{suffix}.rlib"]
    binary=work/"fixture"
    subprocess.run(["rustc",*flags,resources/"install_bundle.rs","-o",binary],check=True,env=env)
    if a.carrier: env["TEST_CARRIER"]="yes"
    if a.fast: env["TEST_FAST"]="yes"
    wd=work/"empty"
    wd.mkdir(mode=0o700)
    subprocess.run([binary,"--test-threads=1","--nocapture"],cwd=wd,check=True,env=env)
    assert not list(wd.iterdir())
