# Extract unchanged component functions; never construct a deployment plan,
# issue a sealed receipt, edit a template on disk or invoke any boot path.
from pathlib import Path
import sys
src = Path(sys.argv[1]).resolve()
out = Path(sys.argv[2]).resolve()
out.mkdir(mode=0o700)
f=(src/'src/resources/install_bundle.rs').read_text()
r=(src/'src/resources/root_image.rs').read_text()
def between(data,start,end):
    assert data.count(start)==data.count(end)==1
    return data[data.index(start):data.index(end)]
def copy(text): return text.strip()+'\n'
s='''#![forbid(unsafe_code)]
use meridian_installed_root::Artifact;
use std::{fs::{self,File}, io::{self,Read}, os::unix::fs::MetadataExt};
#[path="install_pe.rs"] mod install_pe;
// Check the unmodified host prerequisite separately, before exercising
// the component in isolation via the local ordinary sha256sum process.
mod original {
 use std::{io,fs,os::unix::fs::MetadataExt,process::{Child,Command,Stdio}};
 fn require(ok:bool,message:&'static str)->io::Result<()>{
     if ok {Ok(())}else{Err(io::Error::other(message))}
 }
'''
s+=copy(between(r,'fn trusted(path:','fn tool('))
s+='''}
mod system_package {
    use std::{process::{Command,Child,Stdio},io};
    pub(super) fn checksum() -> io::Result<Child> {
        Command::new("/usr/bin/sha256sum").env_clear().env("LC_ALL","C")
            .stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()
    }
}
'''
s+=copy(between(f,'fn hex<const','fn artifact('))
s+=copy(between(f,'fn regular(','fn verify_record('))
s+=copy(f[f.index('// Keep the same plan-bounded PE'):])
s+=Path(__file__).with_name('exercise.rs').read_text()
(out/'install_pe.rs').write_bytes((src/'src/resources/install_pe.rs').read_bytes())
(out/'suite.rs').write_text(s)
