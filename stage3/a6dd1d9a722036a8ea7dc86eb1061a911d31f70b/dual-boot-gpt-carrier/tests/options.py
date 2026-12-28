"""Only the receiver option parser; BYTES / SHA256 below are literal syntax markers."""
from pathlib import Path
import os, subprocess, tempfile
if not __debug__ or os.geteuid()==0: raise RuntimeError('ordinary user and Python assertions required')
os.umask(0o077)
res=Path('src/resources')
def part(name,begin,end):
    data=(res/name).read_text()
    return data[data.index(begin):data.index(end)]
source='''#![forbid(unsafe_code)]
#![allow(dead_code)]
'''+part('install_bundle.rs','fn hex<','fn artifact(')+'''
mod system_package {
use std::io;
mod uefi_image {
use std::{ffi::{OsStr, OsString},io};
'''+part('uefi_image.rs','type Guid =','const VOLUME:')+part('uefi_image.rs','pub(super) struct Parameters','fn zeroed(')+'''
}
'''+part('system_package.rs','pub(super) struct ImageRequest','fn produce(')+'''
const D: &str = "391a2b3c-2745-4162-8536-6a7b9c0def10";
const E: &str = "84b08f67-81fe-4e53-a829-39ae487c2de3";
fn parsed(args:&[&str]) -> Option<Option<bool>> {
    let v=args.iter().map(std::ffi::OsString::from).collect::<Vec<_>>();
    let (remaining,request)=image_option(&v).ok()?;
    if remaining.len()!=3 {return None;}
    Some(request?.disk.map(|_p|{
        #[cfg(mrd_offline_dual)] { _p.dual }
        #[cfg(not(mrd_offline_dual))] { false }
    }))
}
#[test]
fn options() {
    assert_eq!(parsed(&["verify-system","BYTES","SHA256","--root-image"]),Some(None));
    let mut rejected=0;
    for (flag,dual) in [("--uefi-image",false),("--dual-image",true)] {
        for pair in [false,true] {
            let mut a=vec!["verify-system","BYTES","SHA256",flag,D,E,if pair {"393216"} else {"262144"},"129024"];
            if pair { a.push("260096"); }
            assert_eq!(parsed(&a),if dual && !cfg!(mrd_offline_dual) {None} else {Some(Some(dual))});
            for (i,x) in [(0,"verify"),(0,"check-system"),(3,"--other"),(4,""),(5,"invalid"),
                       (6,"393217"),(6,"0262144"),(7,"129025"),(7,"+129024")] {
                let mut n=a.clone(); n[i]=x;
                assert_eq!(parsed(&n),None);
                rejected+=1;
            }
            for tail in ["--root-image","--target-layout","--dual-image","--uefi-image","260096"] {
                let mut n=a.clone(); n.push(tail);
                assert_eq!(parsed(&n),None);
                rejected+=1;
            }
            a.pop();
            assert_eq!(parsed(&a),None);
            rejected+=1;
        }
    }
    println!("dual compiled={} root, A/B UEFI, A/B dual shape, {rejected} invalid arrays",cfg!(mrd_offline_dual));
}}
'''
with tempfile.TemporaryDirectory() as tmp:
    d=Path(tmp)
    (d/'options.rs').write_text(source)
    for extra in [[],['--cfg','mrd_offline_dual']]:
        subprocess.run(['rustc','--edition=2021','-Dwarnings','--test','--cfg','mrd_offline_root',*extra,'options.rs','-o','options'],cwd=d,check=True)
        subprocess.run([d/'options','--nocapture'],cwd=d,check=True)
