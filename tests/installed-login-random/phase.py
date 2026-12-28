"""Standalone transition tests. No kernel, issuer, credential or RNG.
Compile the three unchanged closure bodies over logical inputs only.
The publication marker is an integer, not a random value or a buffer.
"""
from pathlib import Path
import subprocess, tempfile

src = Path("src/kernel/protected_console.rs").read_text()
part = src.split("mod login_random {",1)[1].split('pub extern "C" fn os_console_claim_v1',1)[0]
assert part.count("supervisor(|s| {") == 3
def body(prefix, suffix):
    assert part.count(prefix)==1
    return part.split(prefix)[1].split(suffix,1)[0]
reserve = body("if !live() || supervisor(|s| {", "}).is_none()")
consume = body("fn os_console_consume_draw_v1(binding: Option<&Binding>) -> bool {", "}).is_some()").split("supervisor(|s| {",1)[1]
deliver = body("let delivered = supervisor(|s| {", "}).is_some()")
assert "let required = Drawn;" in src and "s.phase != required" in src
template = """
#[derive(Copy,Clone,PartialEq)]
enum Phase { Idle, Submitted, Drawing, Generating, Drawn, Claimed, Lost }
use Phase::*;
struct Abstract { phase:Phase, binding:u8, owner:bool, approved:bool }
impl Abstract {
 fn owner(&self)->bool { self.owner }
 fn approved(&self)->bool { self.approved }
 fn retire(&mut self, p:Phase) { self.phase=p; }
}
fn reserve(s:&mut Abstract,b:&u8)->Option<()> { @reserve }
fn consume(s:&mut Abstract,binding:Option<&u8>)->Option<()> { @consume }
fn deliver(s:&mut Abstract,b:&u8,ok:bool,out:&mut i32)->Option<()> {
 let staged=1;
 @deliver
}
fn main() {
 let mut checked=0;
 for phase in [Idle,Submitted,Drawing,Generating,Drawn,Claimed,Lost] {
  for flags in 0..16 {
   let owner=flags&1!=0;
   let approved=flags&2!=0;
   let same=flags&4!=0;
   let ok=flags&8!=0; // combined generation, reference return and later issuer check
   let expected=owner && approved && same;
   let fresh=|| Abstract {phase, binding:u8::from(same),owner,approved};
   let mut s=fresh();
   assert_eq!(reserve(&mut s,&1).is_some(),phase==Submitted && expected);
   let mut s=fresh();
   assert_eq!(consume(&mut s,Some(&1)).is_some(),phase==Drawing && expected);
   let mut s=fresh(); let mut out=0;
   let sent=deliver(&mut s,&1,ok,&mut out).is_some();
   assert_eq!(sent,phase==Generating && expected && ok);
   assert_eq!(out,i32::from(sent));
   if sent { assert!(s.phase==Drawn); }
   if owner && same && (phase==Drawing || (phase==Generating && !ok)) { assert!(s.phase==Idle); }
   if phase==Submitted && expected {
      assert!(reserve(&mut s,&1).is_some());
      assert!(reserve(&mut s,&1).is_none());
      assert!(consume(&mut s,Some(&1)).is_some());
      assert!(consume(&mut s,Some(&1)).is_none());
      assert_eq!(deliver(&mut s,&1,ok,&mut out).is_some(),ok);
      assert_eq!(out,i32::from(ok));
      assert!(reserve(&mut s,&1).is_none());
      assert!(consume(&mut s,Some(&1)).is_none());
      let mut repeat=0;
      assert!(deliver(&mut s,&1,true,&mut repeat).is_none() && repeat==0);
   }
   checked+=1;
  }
 }
 println!("abstract-only combinations={checked} transitions={} no resource, grant or sample",3*checked);
}
"""
text=template.replace("@reserve",reserve).replace("@consume",consume).replace("@deliver",deliver)
with tempfile.TemporaryDirectory() as d:
    p=Path(d)/"states.rs"
    p.write_text(text)
    for level in ("2","s"):
        subprocess.run(["rustc","--edition=2021","-Dwarnings","-C","opt-level="+level,str(p),"-o",d+"/states"],check=True)
        subprocess.run([d+"/states"],check=True)
