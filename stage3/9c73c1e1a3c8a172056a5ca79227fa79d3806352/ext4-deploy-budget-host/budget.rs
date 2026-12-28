// Appended as a child of ext4_mount in the *external host copy* only.
// Only metadata pages in memory: no deployment record, file content, image or device.
extern crate std;
use super::*;
use std::{println, vec::Vec};

const EXPECTED: Guid = [0x32;16];
const PEER: u32 = 0x8000_0000;
const GUARD: bool = cfg!(budget_guard);
static ZERO: Block = [0;4096];

fn w16(b:&mut [u8], off:usize, n:u32) { b[off..off+2].copy_from_slice(&u16::try_from(n).unwrap().to_le_bytes()); }
fn w32(b:&mut [u8], off:usize, n:u32) { b[off..off+4].copy_from_slice(&n.to_le_bytes()); }
fn put_bit(b:&mut Block, n:u32, value:bool) {
    let byte=&mut b[(n/8) as usize];
    if value { *byte |= 1<<(n%8); } else { *byte &= !(1<<(n%8)); }
}
fn mk_dir(table:&mut Block, page:&mut Block, ino:u32, addr:u32, mode:u32, extra:&[(u32,u8,&[u8])]) {
    let at=(ino as usize-1)*256;
    let node=&mut table[at..at+256];
    w16(node,0,0o40000|mode);
    w32(node,4,4096);
    w16(node,26,2+extra.iter().filter(|v|v.1==2).count() as u32);
    w32(node,28,8); w32(node,32,0x80000); w16(node,40,0xf30a); w16(node,42,1);
    w16(node,44,4); w16(node,56,1); w32(node,60,addr); w16(node,128,32);
    let seed=crc(crc(crc(!0,&EXPECTED),&ino.to_le_bytes()),&node[100..104]);
    let checksum=crc(seed,node);
    w16(node,124,checksum&65535); w16(node,130,checksum>>16);
    let mut at=0;
    let prefix:[(u32,u8,&[u8]);2]=[(ino,2,b"."),(2,2,b"..")];
    for (i,&(num,kind,name)) in prefix.iter().chain(extra).enumerate() {
        let length=if i+1==2+extra.len() {4084-at} else {(name.len()+11)&!3};
        w32(page,at,num); w16(page,at+4,length as u32);
        page[at+6]=name.len() as u8; page[at+7]=kind;
        page[at+8..at+8+name.len()].copy_from_slice(name);
        at+=length;
    }
    page[4084..4092].copy_from_slice(&[0,0,0,0,12,0,0,0xde]);
    let digest=crc(seed,&page[..4084]);
    w32(page,4092,digest);
}

struct Fixture {
    meta:[Block;5], dir:[Block;3], peer:Block, first:u32, blocks:u32, inodes:u32,
    role:u32, missing:Option<u32>, calls:Vec<u32>, sparse:bool,
}
impl Fixture {
    fn new(role:u32, inodes:u32, actual:u32, report:u32, group:u32, sparse:bool, populated:bool) -> Self {
        let blocks=if sparse {32768} else {8192};
        let first=4+inodes/16;
        let mut f=Self{meta:[[0;4096];5],dir:[[0;4096];3],peer:[0;4096],first,blocks,inodes,
                       role,missing:None,calls:Vec::new(),sparse};
        let used_inodes=if role==HOME {10} else if populated {13} else {12};
        let free=inodes-used_inodes;
        let sb=&mut f.meta[0][1024..2048];
        for (offset,n) in [(0,inodes),(4,blocks),(12,blocks-report),(16,free),(0x18,2),(0x1c,2),
                            (0x20,32768),(0x24,32768),(0x28,inodes),(0x4c,1),(0x54,11),
                            (0x60,0xc2),(0x64,0x440)] { w32(sb,offset,n); }
        for (offset,n) in [(0x38,0xef53),(0x3a,1),(0x58,256),(0xfe,64),(0x15c,32),(0x15e,32)] {
            w16(sb,offset,n);
        }
        sb[0x175]=1; sb[0x68..0x78].copy_from_slice(&EXPECTED);
        let cs=crc(!0,&sb[..0x3fc]); w32(sb,0x3fc,cs);
        let desc=&mut f.meta[1];
        w32(desc,0,2); w32(desc,4,3); w32(desc,8,4); w16(desc,12,blocks-group);
        w16(desc,14,free); w16(desc,16,if role==HOME {1} else {3}); w16(desc,18,4); w16(desc,28,free);
        f.meta[2].fill(0xff);
        for n in actual..blocks { put_bit(&mut f.meta[2],n,false); }
        if sparse {
            put_bit(&mut f.meta[2],actual-1,false);
            put_bit(&mut f.meta[2],blocks-1,true);
        }
        f.meta[3].fill(0xff);
        for n in used_inodes..inodes { put_bit(&mut f.meta[3],n,false); }
        f.update_group();
        if role==HOME {
            mk_dir(&mut f.meta[4],&mut f.dir[0],2,first,0o755,&[]);
        } else {
            mk_dir(&mut f.meta[4],&mut f.dir[0],2,first,0o755,&[(11,2,b"home"),(12,2,b"root")]);
            let entry:[(u32,u8,&[u8]);1]=[(13,1,b"test")];
            mk_dir(&mut f.meta[4],&mut f.dir[1],11,first+1,0o755,if populated {&entry} else {&[]});
            mk_dir(&mut f.meta[4],&mut f.dir[2],12,first+2,0o700,&[]);
        }
        w16(&mut f.peer,1024+0x38,0xef53);
        f.peer[1024+0x68..1024+0x78].fill(0x99);
        f
    }
    fn update_group(&mut self) {
        let seed=crc(!0,&EXPECTED);
        let b=crc(seed,&self.meta[2]);
        let i=crc(seed,&self.meta[3][..(self.inodes/8) as usize]);
        let d=&mut self.meta[1][..64];
        w16(d,24,b&65535); w16(d,56,b>>16); w16(d,26,i&65535); w16(d,58,i>>16);
        w16(d,30,0);
        let n=crc(crc(seed,&0u32.to_le_bytes()),d);
        w16(d,30,n&65535);
    }
    fn view(&mut self)->View {
        self.calls.clear();
        View{sectors:self.blocks*8,peers:u32::from(self.role!=ROOT_A),context:(self as *mut Self).cast(),read:Some(read_page)}
    }
    fn basic(&self) -> &[u32] { if self.role==ROOT_A { &[0,1,4] } else { &[0,PEER,1,4] } }
    fn check(&mut self, step:Step) -> u32 {
        let role=self.role;
        let v=self.view();
        let mut source=unsafe{volume(&v)}.ok().unwrap();
        let r=match step {
            Step::Anchor => anchors(&mut source,EXPECTED,role).map(|_| ()),
            Step::Root => ext4_system::budget_capture(&mut source,EXPECTED),
            Step::Pin => { let mut seal=Seal::EMPTY; pin(&mut source,EXPECTED,&mut seal) },
            Step::Home | Step::Ordinary => {
                let mut out=Report{uuid:[0x7f;16],blocks:11,uid:11,gid:11,mode:11};
                let s=unsafe{if matches!(step,Step::Home) {os_ext4_probe_installed_home_v1(&v,&EXPECTED,&mut out)}
                             else {os_ext4_probe_v1(&v,&mut out)}};
                let expected=if matches!(s,Status::Ok) {(EXPECTED,self.blocks,0,0,0o755)} else {([0;16],0,0,0,0)};
                assert_eq!((out.uuid,out.blocks,out.uid,out.gid,out.mode), expected);
                return s as u32;
            }
        };
        match r {Ok(())=>Status::Ok as u32,Err(e)=>e as u32}
    }
}
unsafe extern "C" fn read_page(context:*mut c_void, peer:u32, n:u32)->*const u8 {
    // The visitor's next loan ends the previous one. Unnamed pages all
    // borrow the same zero page; they do not hold any file contents.
    let f=unsafe{&mut *context.cast::<Fixture>()};
    let id=if peer!=0 {PEER} else {n};
    f.calls.push(id);
    if f.missing==Some(id) {return core::ptr::null();}
    if peer!=0 {return f.peer.as_ptr();}
    if let Some(b)=f.meta.get(n as usize) {return b.as_ptr();}
    if let Some(b)=f.dir.get(n.wrapping_sub(f.first) as usize) {return b.as_ptr();}
    ZERO.as_ptr()
}
#[derive(Clone,Copy,Debug)]
enum Step {Anchor, Root, Pin, Home, Ordinary}
fn paths(role:u32)->[Step;3] { [Step::Anchor,Step::Pin,if role==HOME {Step::Home} else {Step::Root}] }
fn directories(role:u32)->u32 { if role==HOME {1} else {3} }
fn exact(f:&mut Fixture, n:u32) {
    let budget_rejection=GUARD && n>512;
    let role=f.role;
    for step in paths(role) {
        // Only the three anchor directories are present. No /bin or
        // system files: a normal capture must fail at that absent path.
        let expected=if budget_rejection || (n>512 && matches!(step,Step::Pin)) {
            TooSmall as u32
        } else if matches!(step,Step::Root) {NotFound as u32} else {Status::Ok as u32};
        assert_eq!(f.check(step),expected,"role={role} n={n} step={step:?}");
        if budget_rejection {assert_eq!(f.calls,f.basic());}
        else if n>512 && matches!(step,Step::Pin) {
            assert_eq!(f.calls.len(),f.basic().len()+1); assert_eq!(f.calls.last(),Some(&2));
        } else {
            assert!(f.calls.contains(&2));
            if !matches!(step,Step::Pin) {assert!(f.calls.contains(&f.first));}
        }
    }
    let ordinary=if role==HOME {Corrupt as u32} else {Status::Ok as u32};
    assert_eq!(f.check(Step::Ordinary),ordinary);
    assert!(f.calls.contains(&f.first));
    if n<=512 {
        let v=f.view(); let mut seal=Seal::EMPTY;
        let mut source=unsafe{volume(&v)}.ok().unwrap();
        assert!(pin(&mut source,EXPECTED,&mut seal).is_ok());
        assert_eq!(seal.count,n);
        let ids=&seal.ids[..n as usize];
        let expected:Vec<u32>=(0..f.blocks).filter(|&id|allocated(&f.meta[2],id)).collect();
        assert_eq!(ids,expected.as_slice());
        assert_eq!(&f.calls[f.basic().len()+1..],ids);
        if f.sparse {assert_eq!(ids.last(),Some(&(f.blocks-1)));}
        f.calls.clear();
        let mut bound=Volume(&v,read_page,None,Some(&seal));
        assert!(confirm(&mut bound,&seal).is_ok());
        assert_eq!(f.calls.as_slice(),ids);
        assert!(anchors(&mut bound,EXPECTED,role).is_ok());
    }
}
#[test]
fn capacity_and_fixed_floor() {
    let mut runs=0;
    for role in [ROOT_A,ROOT_B,HOME] {
        for n in [511,512,513] {
            // Counts vary at fixed inode density; and independently, at
            // an inode density making the directories use the final space.
            for (inodes,sparse) in [(4096,false),(4096,true),((n-4-directories(role))*16,false)] {
                exact(&mut Fixture::new(role,inodes,n,n,n,sparse,false),n);
                runs+=1;
            }
        }
        let n=516+directories(role);
        exact(&mut Fixture::new(role,8192,n,n,n,false,false),n);
        runs+=1;
    }
    println!("exact profiles={runs}: 3 roles x (511/512/513 x dense/sparse/fixed floor + 8192 inodes), guard={GUARD}");
}
#[test]
fn inconsistent_counts_and_bitmaps() {
    let mut runs=0;
    for role in [ROOT_A,ROOT_B,HOME] {
        for (inodes,actual,sb,group,mutation) in [
            (4096,513,512,512,0),(4096,512,511,511,0),(4096,512,513,513,0),
            (4096,513,512,513,0),(4096,512,513,512,0),(4096,512,512,512,1),
            (4096,512,512,512,2),(4096,512,512,512,3),
            (8192,519,512,512,0),(8192,519,516,516,0),
        ] {
            let mut f=Fixture::new(role,inodes,actual,sb,group,false,false);
            if mutation!=0 {
                let n=match mutation {1=>2,2=>f.first,_=>8192};
                put_bit(&mut f.meta[2],n,false);
                put_bit(&mut f.meta[2],700,true);
                f.update_group();
            }
            for step in paths(role) {
                // pin alone checks allocation counts and metadata but not
                // directory membership; the caller must still run anchors.
                let expected=if GUARD && sb==513 && group==513 {TooSmall as u32}
                    else if mutation==2 && matches!(step,Step::Pin) {Status::Ok as u32}
                    else {Corrupt as u32};
                assert_eq!(f.check(step),expected,"role={role} actual={actual} sb={sb} group={group} mutation={mutation} {step:?}");
                if inodes==8192 {assert_eq!(f.calls,[0]);}
                else if sb==group && sb<=512 {assert!(f.calls.contains(&2));}
                if expected==TooSmall as u32 {assert_eq!(f.calls,f.basic());}
            }
            assert_eq!(f.check(Step::Ordinary),Corrupt as u32);
            runs+=1;
        }
    }
    println!("inconsistent profiles={runs}: under/over, count disagreement, fixed metadata, root, padding");
}
#[test]
fn identities_scope_and_io() {
    let mut runs=0;
    for role in [ROOT_A,ROOT_B,HOME] {
        for n in [512,513] {
            let mut f=Fixture::new(role,4096,n,n,n,false,false);
            let v=f.view();
            let mut source=unsafe{volume(&v)}.ok().unwrap();
            assert!(matches!(anchors(&mut source,[7;16],role),Err(Identity)));
            assert_eq!(f.calls,[0]);
            if role!=ROOT_A {
                f.peer[1024+0x68..1024+0x78].copy_from_slice(&EXPECTED);
                for step in paths(role) {assert_eq!(f.check(step),Duplicate as u32);assert_eq!(f.calls,[0,PEER]);}
                f.peer[1024+0x68..1024+0x78].fill(0x99);
            }
            for missing in [0,1,4,2] {
                f.missing=Some(missing);
                for step in paths(role) {
                    let expected=if GUARD && n>512 && missing==2 {TooSmall as u32} else {Io as u32};
                    assert_eq!(f.check(step),expected);
                }
            }
            runs+=1;
        }
    }
    for role in [ROOT_A,ROOT_B] {
        let mut f=Fixture::new(role,4096,512,512,512,false,true);
        assert_eq!(f.check(Step::Anchor),if role==ROOT_A {Status::Ok as u32} else {Unsupported as u32});
        runs+=1;
    }
    println!("identity/I-O/scope profiles={runs}: wrong UUID, duplicate peer, short loans, A/B populated mountpoint");
}
