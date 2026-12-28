// Rust 1.85, edition 2021. Standalone synthetic host proof only.
// The fixture is sparse in-process metadata, not a disk, issuer or login.
use std::{cell::Cell,collections::{BTreeMap,BTreeSet},num::{NonZeroU32,NonZeroU64}};
use meridian_slot::ordered::{Binding,Location,audit::Source,home::{self,Workspace,
    catalogue::{View,initial::{self,Parent},claims::{Ticket,Marker,published::{
        Published,Position,Fence,Stable,Rejection,verify}}}}};

type Page=[u8;4096];
const BLOCKS:u32=2048;
const INODES:u32=128;
const JOURNAL:u32=256;
const T:u32=1_600_000_000;
const NAME:&[u8]=b"sample_a-1";
const FIRST:u64=0xf0ad0000_00102030;
const GEN:u32=0xa010_0001;

fn w16(b:&mut[u8],p:usize,n:u16){b[p..p+2].copy_from_slice(&n.to_le_bytes());}
fn w32(b:&mut[u8],p:usize,n:u32){b[p..p+4].copy_from_slice(&n.to_le_bytes());}
fn be(b:&mut[u8],p:usize,n:u32){b[p..p+4].copy_from_slice(&n.to_be_bytes());}
fn crc(mut x:u32,t:&[u8])->u32{for b in t{x^=*b as u32;for _ in 0..8{x=(x>>1)^(0u32.wrapping_sub(x&1)&0x82f63b78);}}x}
fn key(seed:u32,n:u32,g:u32)->u32{crc(crc(seed,&n.to_le_bytes()),&g.to_le_bytes())}
fn binding(n:u8,role:Location,view:u64,mount:u64,epoch:u64)->Binding{
    Binding{partuuid:[n;16],fs_uuid:[n+1;16],blocks:BLOCKS,location:role,view,mount,epoch}
}
fn fence(b:bool,k:u8,files:u32,edits:u32)->Fence{
    let c=Position{binding:binding(5,Location::HomeInRoot,10,11,70),next:40+k as u32};
    let r=Position{binding:binding(1,Location::HomeInRoot,2,3,13),next:100+if b {0}else{files+edits}};
    let h=Position{binding:binding(3,Location::SeparateHome,2,4,13),next:104+files+edits};
    Fence{control:c,root:r,home:b.then_some(h)}
}
fn ticket(f:&Fence,k:u8)->Ticket{Ticket{control:f.control.binding,directory_generation:8,
    first_claim:NonZeroU64::new(FIRST).unwrap(),first_generation:NonZeroU32::new(GEN).unwrap(),
    ordinal:k,issued:T}}
fn body(f:&Fence,k:u8,name:&[u8])->[u8;120]{
    let mut a=[0u8;120];a[..8].copy_from_slice(b"MFAC\x01\x01\x01\x00");
    a[8..16].copy_from_slice(&(FIRST+u64::from(k)-1).to_le_bytes());
    w32(&mut a,16,1000);w32(&mut a,20,1000);w16(&mut a,24,0o700);
    a[32..48].copy_from_slice(&f.root.binding.partuuid);
    a[48..64].copy_from_slice(&f.root.binding.fs_uuid);
    if let Some(h)=f.home{a[5]=2;a[64..80].copy_from_slice(&h.binding.partuuid);
                        a[80..96].copy_from_slice(&h.binding.fs_uuid);}
    a[96..96+name.len()].copy_from_slice(name);a
}
fn expectation<'a>(f:&Fence,k:u8,a:&'a[u8;120])->Published<'a>{
    let m=Marker{ticket:ticket(f,k),target:View{root:f.root.binding,home:f.home.map(|p| p.binding),
                                               directory:12,generation:6}, bytes:a};
    let b=f.home.is_some();
    Published{marker:m,record:14,parent:Parent{inode:if b{2}else{13},generation:if b{4}else{7}},
        directory:if b{12}else{15}}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Shape{
    Normal,Empty,Pending,Absent,WrongParent,WrongRecord,RecordTime,PublicationTime,
    WrongHome,HomeTime,WrongClaim,WrongUser,WrongMode,BadReserved,ExtraUser,ExtraAccount,
    Hidden,Foreign,Link,Directory,DotDot,HiddenName,Backslash,Duplicate,WrongOwner,
    WrongGroup,BadMode,WrongAncestor,UnknownPath,WrongBook,WrongMarker,DirTimeFraction,
}
struct Build{
    seed:u32, m:BTreeMap<u32,Page>, used:BTreeSet<u32>, ids:BTreeSet<u32>, dirs:u32,
    private:BTreeSet<u32>,
}
type Entry=(u32,u8,Vec<u8>);
fn item(n:u32,k:u8,s:&[u8])->Entry{(n,k,s.to_vec())}
fn addr(n:u32)->u32{match n{2=>12,11=>13,8=>JOURNAL,_=>24+n}}
impl Build{
    fn reserve(&mut self,block:u32,len:u32){for n in block..block+len{assert!(self.used.insert(n));}}
    fn start(p:Position,wt:u32)->Self{
        let mut this=Self{seed:crc(!0,&p.binding.fs_uuid),m:BTreeMap::new(),
            used:(0..4+INODES/16).collect(),ids:(1..=10).collect(),dirs:0,private:BTreeSet::new()};
        for i in 0..4+INODES/16{this.m.insert(i,[0;4096]);}
        this.inode(8,0o100600,0,0,1,4096*1024,0,0,0,0,None,false);
        let mut h=[0;4096];
        for (off,val) in [(0,0xc03b3998),(4,4),(12,4096),(16,1024),(20,1),(24,p.next),(64,1)]{
            be(&mut h,off,val);
        }
        h[48..64].copy_from_slice(&p.binding.fs_uuid);
        this.m.insert(JOURNAL,h);for i in 1..=11{this.m.insert(JOURNAL+i,[0;4096]);}
        let j=this.m[&4];
        let s=&mut this.m.get_mut(&0).unwrap()[1024..2048];
        for (off,val) in [(0,INODES),(4,BLOCKS),(0x18,2),(0x1c,2),(0x20,32768),(0x24,32768),
            (0x28,INODES),(0x30,wt),(0x4c,1),(0x54,11),(0x5c,0xc),(0x60,0xc2),(0x64,0x440),(0xe0,8)]{
            w32(s,off,val);
        }
        for (off,val) in [(0x38,0xef53),(0x3a,1),(0x58,256),(0xfe,64),(0x15c,32),(0x15e,32)]{w16(s,off,val);}
        s[0x175]=1;s[0xfd]=1;s[0x68..0x78].copy_from_slice(&p.binding.fs_uuid);
        s[0x10c..0x148].copy_from_slice(&j[7*256+40..7*256+100]);w32(s,0x14c,4096*1024);
        this.inode(11,0o40700,0,0,2,16384,0,0,0,0,None,false);
        this
    }
    fn inode(&mut self,n:u32,mode:u16,uid:u16,gid:u16,links:u16,size:u32,g:u32,version:u32,birth:u32,change:u32,claim:Option<u64>,fract:bool){
        if n>10{assert!(self.ids.insert(n));}
        if mode&0xf000==0x4000{self.dirs+=1;}
        let b=addr(n);
        self.reserve(b,size.div_ceil(4096));
        let i=((n-1)%16*256) as usize;
        let t=&mut self.m.get_mut(&(4+(n-1)/16)).unwrap()[i..i+256];
        for (off,val) in [(0,mode),(2,uid),(24,gid),(26,links),(40,0xf30a),(42,1),(44,4),
            (56,size.div_ceil(4096) as u16),(128,32)]{w16(t,off,val);}
        for (off,val) in [(4,size),(8,birth),(12,change),(16,if mode==0o100600 && version==2 && uid==0{birth}else{change}),
            (28,size.div_ceil(4096)*8),(32,0x80000),(36,version),(60,b),(100,g),(144,birth)]{w32(t,off,val);}
        if fract{w32(t,148,4);}
        if let Some(claim)=claim{
            w32(t,160,0xea020000);t[164]=13;t[165]=4;w16(t,166,84);w32(t,172,8);
            t[180..193].copy_from_slice(b"meridian.home");t[248..256].copy_from_slice(&claim.to_le_bytes());
        }
        let c=crc(key(self.seed,n,g),t);w16(t,124,c as u16);w16(t,130,(c>>16) as u16);
    }
    fn dir(&mut self,n:u32,p:u32,g:u32,version:u32,created:u32,change:u32,kind:u16,id:u16,
           claim:Option<u64>,fract:bool,rows:Vec<Entry>){
        let mut entries=vec![item(n,2,b"."),item(p,2,b"..")];entries.extend(rows);
        let links=entries.iter().filter(|e|e.1==2).count();
        self.inode(n,kind,id,id,links as u16,4096,g,version,created,change,claim,fract);
        let mut a=[0u8;4096];let mut off=0;
        for (i,(ino,ty,name)) in entries.iter().enumerate(){
            let used=if i+1==entries.len(){4084-off}else{(8+name.len()).next_multiple_of(4)};
            w32(&mut a,off,*ino);w16(&mut a,off+4,used as u16);
            a[off+6]=name.len() as u8;a[off+7]=*ty;
            a[off+8..off+8+name.len()].copy_from_slice(name);off+=used;
        }
        a[4084..4092].copy_from_slice(&[0,0,0,0,12,0,0,0xde]);
        let c=crc(key(self.seed,n,g),&a[..4084]);w32(&mut a,4092,c);
        self.m.insert(addr(n),a);
    }
    fn complete(mut self)->Self{
        let fi=INODES-self.ids.len() as u32;
        let fb=BLOCKS-self.used.len() as u32;
        let mut bb=[0xffu8;4096];let mut ib=[0xffu8;4096];
        for i in 0..BLOCKS{if !self.used.contains(&i){bb[(i/8)as usize]&=!(1<<(i%8));}}
        for i in 0..INODES{if !self.ids.contains(&(i+1)){ib[(i/8)as usize]&=!(1<<(i%8));}}
        let bc=crc(self.seed,&bb);let ic=crc(self.seed,&ib[..(INODES/8)as usize]);
        self.m.insert(2,bb);self.m.insert(3,ib);
        let s=&mut self.m.get_mut(&0).unwrap()[1024..2048];
        w32(s,12,fb);w32(s,16,fi);let c=crc(!0,&s[..0x3fc]);w32(s,0x3fc,c);
        let d=&mut self.m.get_mut(&1).unwrap()[..64];
        w32(d,0,2);w32(d,4,3);w32(d,8,4);
        for (off,val) in [(12,fb),(14,fi),(16,self.dirs),(18,4),(24,bc),(26,ic),
                          (28,INODES-*self.ids.last().unwrap()),(56,bc>>16),(58,ic>>16)]{
            w16(d,off,val as u16);
        }
        let sum=crc(crc(self.seed,&[0;4]),d) as u16;w16(d,30,sum);
        self
    }
}
fn base()->Vec<Entry>{vec![item(11,2,b"lost+found")]}
fn book(f:&Fence,k:u8,s:Shape)->Build{
    let mut a=Build::start(f.control,T);
    let mut root=base();root.push(item(12,2,b"claims"));
    a.dir(2,2,4,0,T-500,T-500,0o40755,0,None,false,root);
    let mut entries=Vec::new();
    for j in 1..=k {
        let n=12+j as u32;let time=T-(k-j)as u32*4;
        let generation=GEN+3*(j-1)as u32+u32::from(s==Shape::WrongBook&&j==1);
        a.inode(n,0o100600,0,0,1,120,generation,1,time,time,None,false);
        let mut page=[0;4096];
        page[..120].copy_from_slice(&body(f,j,if s==Shape::WrongMarker&&j==k{b"other"}else{NAME}));
        a.m.insert(addr(n),page);
        entries.push(item(n,1,format!("{j:02}").as_bytes()));
    }
    a.dir(12,2,8,k as u32,T-500,T,0o40700,0,None,false,entries);
    a.complete()
}
fn homes(a:&mut Build,k:u8,num:u32,edits:u32,s:Shape,n:u32,p:u32)->Vec<Entry>{
    use Shape::*;
    if matches!(s,Empty|Absent){return vec![];}
    let mut children=Vec::new();
    for j in 0..num{
        let child=n+1+j;
        let edit=if j==0 {edits} else {0};
        let modified=if edit==0 {T+4+j} else {T+3+num+edit};
        a.inode(child,if s==BadMode{0o100644}else{0o100600},if s==WrongOwner{1001}else{1000},
            if s==WrongGroup{1001}else{1000},if s==Link{2}else{1},13,1033+j,1+edit,
            T+4+j,modified,None,false);
        a.private.insert(addr(child));
        let name=match s{DotDot=>b"../other".to_vec(),HiddenName=>b".other".to_vec(),
             Backslash=>b"a\\b".to_vec(),Duplicate=>b"same".to_vec(),
             _=>format!("f{j:02}.txt").into_bytes()};
        children.push(item(child,if s==Foreign{7}else if s==Directory{2}else{1},&name));
    }
    a.dir(n,if s==WrongAncestor{99}else{p},GEN+3*(k as u32-1)+2+u32::from(s==WrongHome),
        1+num,T+2+u32::from(s==HomeTime),if num==0{T+2}else{T+3+num},if s==WrongMode{0o40755}else{0o40700},
        if s==WrongUser{1001}else{1000},Some(FIRST+k as u64-1+u64::from(s==WrongClaim)),
        s==DirTimeFraction,children);
    let mut entries=vec![item(n,2,if s==UnknownPath{b"other"}else{NAME})];
    if s==ExtraUser{
        a.dir(n+num+1,p,2,1,T+1,T+1,0o40700,0,None,false,vec![]);
        entries.push(item(n+num+1,2,b"another"));
    }
    entries
}
fn target(f:&Fence,k:u8,num:u32,edits:u32,s:Shape)->Build{
    use Shape::*;
    let b=f.home.is_some();
    let mut a=Build::start(f.root,if b||num==0{T+3}else{T+3+num+edits});
    let mut root=base();root.push(item(12,2,b"accounts"));root.push(item(13,2,b"home"));
    a.dir(2,2,4,0,T-500,T-500,0o40755,0,None,false,root);
    let mut rows=vec![];
    if s!=Empty{
        let created=T+1+u32::from(s==RecordTime);
        let changed=if s==Pending{created}else{T+3+u32::from(s==PublicationTime)};
        let generation=GEN+3*(k as u32-1)+1+u32::from(s==WrongRecord);
        a.inode(14,0o100600,0,0,1,120,generation,if s==Pending{1}else{2},created,changed,None,false);
        let mut page=[0;4096];page[..120].copy_from_slice(&body(f,k,NAME));
        if s==BadReserved{page[29]=1;}
        a.m.insert(addr(14),page);
        rows.push(item(14,1,if s==Pending{b"pending"}else{b"account"}));
    }
    if s==ExtraAccount{
        a.inode(98,0o100600,0,0,1,120,555,1,T,T,None,false);
        rows.push(item(98,1,b"pending"));
    }
    a.dir(12,2,6,2,T-500,T+3,0o40700,0,None,false,rows);
    let under=if !b||s==Hidden{homes(&mut a,k,num,edits,s,15,13)}else{vec![]};
    a.dir(13,2,7+u32::from(!b&&s==WrongParent),1,T-500,T+2,0o40755,0,None,false,under);
    a.complete()
}
fn separate(f:&Fence,k:u8,num:u32,edits:u32,s:Shape)->Build{
    let mut a=Build::start(f.home.unwrap(),if num==0{T+2}else{T+3+num+edits});
    let mut root=base();root.extend(homes(&mut a,k,num,edits,s,12,2));
    a.dir(2,2,4+u32::from(s==Shape::WrongParent),1,T-500,T+2,0o40755,0,None,false,root);
    a.complete()
}
struct Fixture {
    frame:Fence, views:Vec<(Binding,Build)>, reads:usize, checks:Cell<usize>,
    fail:usize, drift:usize, changed:Fence, switch:usize,
}
impl Fixture{
    fn new(b:bool,k:u8,num:u32,edits:u32,s:Shape)->Self{
        let frame=fence(b,k,num,edits);
        let mut views=vec![(frame.control.binding,book(&frame,k,s)),(frame.root.binding,target(&frame,k,num,edits,s))];
        if let Some(h)=frame.home{views.push((h.binding,separate(&frame,k,num,edits,s)));}
        let mut changed=frame;changed.root.binding.epoch+=1;
        Self{frame,views,reads:0,checks:Cell::new(0),fail:0,drift:0,changed,switch:0}
    }
    fn reset(&mut self){self.reads=0;self.checks.set(0);self.fail=0;self.drift=0;self.switch=0;}
}
impl Source for Fixture{
    fn read(&mut self,id:&Binding,n:u32,out:&mut Page)->bool{
        self.reads+=1;if self.reads==self.fail{return false;}
        let v=&self.views.iter().find(|(d,_)|d==id).expect("outside scope").1;
        assert!(!v.private.contains(&n),"attempt to read ordinary payload");
        *out=*v.m.get(&n).unwrap_or_else(||panic!("unexpected page {n}"));
        true
    }
}
impl Stable for Fixture{
    fn fence(&self)->Option<&Fence>{
        let n=self.checks.get()+1;self.checks.set(n);
        if self.drift!=0&&n>=self.drift{None}
        else if self.switch!=0&&n>=self.switch{Some(&self.changed)}
        else{Some(&self.frame)}
    }
}
fn main(){
    use Rejection::*;
    let mut ws=Box::new(Workspace::EMPTY);
    let mut valid=0;let mut bad=0;let mut initial_ok=0;
    for b in [false,true]{
        for (k,num,edits) in [(1,0,0),(1,1,0),(1,1,5),(3,2,0),(62,62,1)]{
            let mut mem=Fixture::new(b,k,num,edits,Shape::Normal);
            let f=mem.frame;
            let bytes=body(&f,k,NAME);
            let p=expectation(&f,k,&bytes);
            let r=verify(&mut mem,&p,&f,&mut ws);
            assert_eq!(r,Ok(()),"layout={b} ordinal={k} files={num} reads={}",mem.reads);
            valid+=1;
            println!("valid {} ordinal={k} files={num} edits={edits} reads={}",if b{"B"}else{"A"},mem.reads);
            let current=f.home.unwrap_or(f.root).binding;
            let h=home::lookup(&mut mem,&current,NAME,&mut ws).unwrap().unwrap();
            assert_eq!((h.inode,h.claim.get(),h.generation.get()),(p.directory,FIRST+k as u64-1,GEN+3*(k as u32-1)+2));
            let initial=initial::lookup(&mut mem,&current,NAME,p.parent,&mut ws);
            if num==0{assert_eq!(initial,Ok(Some((h,T+2))));}else{assert!(initial.is_err());}
            initial_ok+=1;
        }
        let mut mem=Fixture::new(b,3,2,3,Shape::Normal);
        let f=mem.frame;
        let a=body(&f,3,NAME);
        let p=expectation(&f,3,&a);
        assert!(verify(&mut mem,&p,&f,&mut ws).is_ok());
        let reads=mem.reads;let checks=mem.checks.get();
        for i in 1..=reads{
            mem.reset();mem.fail=i;
            assert_eq!(verify(&mut mem,&p,&f,&mut ws),Err(Io));
            assert_eq!(mem.reads,i,"read proceeded after failure");
            bad+=1;
        }
        for i in 1..=checks{
            for revoked in [false,true]{
                mem.reset();
                if revoked{mem.drift=i;}else{mem.switch=i;}
                assert_eq!(verify(&mut mem,&p,&f,&mut ws),Err(Stale),"at fence {i}");
                assert_eq!(mem.checks.get(),i,"extra fence observation");
                bad+=1;
            }
        }
        println!("fail-stop {} io={reads} changed={} lost={}",if b{"B"}else{"A"},checks,checks);
        for i in 0..120{
            mem.reset();let mut t=a;t[i]^=1;
            let item=expectation(&f,3,&t);
            assert!(verify(&mut mem,&item,&f,&mut ws).is_err(),"byte {i}");
            bad+=1;
        }
        for name in [b"root".as_slice(),b"",b"123",b"../bad",b"a/b",b"bad\\a",b"a\0x",b"abcdefghijklmnopqrstuvwx"]{
            mem.reset();let t=body(&f,3,name);
            let item=expectation(&f,3,&t);
            assert_eq!(verify(&mut mem,&item,&f,&mut ws),Err(InvalidRequest));
            assert_eq!(mem.reads,0);bad+=1;
        }
        for i in 0..15{
            mem.reset();let mut item=expectation(&f,3,&a);
            match i{
                0=>item.record=0, 1=>item.record=12, 2=>item.record=4097, 3=>item.directory=11,
                4=>item.directory=4097, 5=>item.parent.inode=if b{13}else{2},
                6=>item.marker.ticket.ordinal=0,7=>item.marker.ticket.ordinal=63,
                8=>item.marker.ticket.first_claim=NonZeroU64::MAX,
                9=>item.marker.ticket.first_generation=NonZeroU32::MAX,
                10=>item.marker.ticket.issued=0x7fff_fffd,
                11=>item.marker.ticket.control.epoch=f.root.binding.epoch,
                12=>item.marker.ticket.control.view=f.root.binding.view,
                13=>item.marker.target.root.mount=f.root.binding.view,
                _=>item.marker.ticket.control.partuuid=f.root.binding.fs_uuid,
            };
            assert_eq!(verify(&mut mem,&item,&f,&mut ws),Err(InvalidRequest),"index {i}");
            assert_eq!(mem.reads,0);bad+=1;
        }
        for i in 0..7{
            mem.reset();let mut item=expectation(&f,3,&a);
            match i {
                0=>item.record=94,1=>item.parent.generation+=1,2=>item.directory=92,
                3=>item.marker.target.generation+=1,4=>item.marker.ticket.first_generation=NonZeroU32::new(GEN+7).unwrap(),
                5=>item.marker.ticket.issued+=1,_=>item.marker.ticket.directory_generation+=1
            }
            assert_eq!(verify(&mut mem,&item,&f,&mut ws),Err(Mismatch),"index {i}");
            bad+=1;
        }
        for side in 0..if b{3}else{2}{
            for next in [0,match side{0=>3,1=>if b{2}else{3},_=>1}]{
                mem.reset();let mut q=f;
                let here=match side{0=>&mut q.control,1=>&mut q.root,_=>q.home.as_mut().unwrap()};
                here.next=next;
                assert_eq!(verify(&mut mem,&p,&q,&mut ws),Err(InvalidRequest));
                assert_eq!(mem.reads,0);bad+=1;
            }
            for field in 0..9{
                mem.reset();let mut q=f;
                let here=match side{0=>&mut q.control,1=>&mut q.root,_=>q.home.as_mut().unwrap()};
                match field{
                    0=>here.binding.mount+=100,1=>here.binding.view+=100,2=>here.binding.epoch+=100,
                    3=>here.binding.partuuid[0]^=1,4=>here.binding.fs_uuid[0]^=1,
                    5=>here.binding.blocks-=1,6=>here.binding.location=if here.binding.location==Location::HomeInRoot{
                        Location::SeparateHome}else{Location::HomeInRoot},
                    7=>here.next+=1,_=>here.next-=1,
                };
                assert_eq!(verify(&mut mem,&p,&q,&mut ws),Err(Stale),"index {side}:{field}");
                assert_eq!(mem.reads,0);bad+=1;
                if field>=7{
                    // Externally stale but internally consistent expectation:
                    // the first independent check of the actual sequence must fail.
                    mem.frame=q;
                    assert_eq!(verify(&mut mem,&p,&q,&mut ws),Err(Stale));
                    assert_ne!(mem.reads,0);
                    mem.frame=f;bad+=1;
                }
            }
        }
        for shape in [Shape::Empty,Shape::Pending,Shape::Absent,Shape::WrongParent,Shape::WrongRecord,
            Shape::RecordTime,Shape::PublicationTime,Shape::WrongHome,Shape::HomeTime,Shape::WrongClaim,
            Shape::WrongUser,Shape::WrongMode,Shape::BadReserved,Shape::ExtraUser,Shape::ExtraAccount,
            Shape::Hidden,Shape::Foreign,Shape::Link,Shape::Directory,Shape::DotDot,Shape::HiddenName,
            Shape::Backslash,Shape::Duplicate,Shape::WrongOwner,Shape::WrongGroup,Shape::BadMode,
            Shape::WrongAncestor,Shape::UnknownPath,Shape::WrongBook,Shape::WrongMarker,Shape::DirTimeFraction]{
            if shape==Shape::Hidden&&!b{continue;}
            let mut m=Fixture::new(b,3,2,3,shape);
            let r=verify(&mut m,&p,&f,&mut ws);
            match shape {
                Shape::Empty|Shape::Absent=>assert_eq!(r,Err(Missing),"{shape:?}"),
                Shape::WrongParent|Shape::WrongRecord|Shape::RecordTime|Shape::PublicationTime|
                Shape::WrongHome|Shape::HomeTime|Shape::WrongClaim|Shape::Pending|Shape::WrongBook|
                Shape::WrongMarker|Shape::DirTimeFraction=>assert_eq!(r,Err(Mismatch),"{shape:?}"),
                _=>assert!(matches!(r,Err(Incomplete|Mismatch)),"layout={b}, {shape:?}: {r:?}"),
            }
            bad+=1;
        }
        for side in 0..if b{3}else{2}{
            for mutate in 0..4{
                let mut m=Fixture::new(b,3,2,3,Shape::Normal);
                let pages=&mut m.views[side].1.m;
                match mutate{
                    0=>pages.get_mut(&0).unwrap()[1024+0x3a]=0,
                    1=>pages.get_mut(&(JOURNAL+1)).unwrap()[5]=1,
                    2=>pages.get_mut(&2).unwrap()[0]^=1,
                    _=>pages.get_mut(&3).unwrap()[1]^=1,
                };
                assert_eq!(verify(&mut m,&p,&f,&mut ws),Err(Incomplete),"bad volume {side}:{mutate}");bad+=1;
            }
        }
        // Whole fresh fixture after editing. Old full fence, new lease, missing B.
        let mut fresh=Fixture::new(b,3,2,4,Shape::Normal);
        let nf=fresh.frame;
        assert_eq!(verify(&mut fresh,&p,&f,&mut ws),Err(Stale));assert_eq!(fresh.reads,0);bad+=1;
        assert_eq!(verify(&mut fresh,&p,&nf,&mut ws),Ok(()));valid+=1;
        // All sides get fresh binding generations on reopen. Keep the
        // original on-volume ticket, times, account bytes and inode IDs.
        let mut remount=Fixture::new(b,3,2,3,Shape::Normal);
        let mut after=remount.frame;
        after.control.binding.view+=100;after.control.binding.mount+=100;
        after.control.binding.epoch+=100;
        after.root.binding.view+=100;after.root.binding.mount+=100;after.root.binding.epoch+=100;
        if let Some(home)=after.home.as_mut(){
            home.binding.view+=100;home.binding.mount+=100;home.binding.epoch+=100;
        }
        remount.frame=after;
        for (id,_) in &mut remount.views{id.view+=100;id.mount+=100;id.epoch+=100;}
        assert_eq!(verify(&mut remount,&p,&f,&mut ws),Err(Stale));assert_eq!(remount.reads,0);bad+=1;
        let pinned=expectation(&after,3,&a);
        assert_eq!(verify(&mut remount,&pinned,&after,&mut ws),Ok(()));valid+=1;
        let mut prior=f;
        prior.home=if b{None}else{fence(true,3,2,3).home};
        mem.reset();
        assert_eq!(verify(&mut mem,&p,&prior,&mut ws),Err(Stale));assert_eq!(mem.reads,0);bad+=1;
        // Reuse the workspace after all failures; the old successful observation cannot leak.
        assert_eq!(verify(&mut mem,&p,&f,&mut ws),Ok(()));valid+=1;
    }
    println!("PASS accepted={valid} rejected={bad} original_lookup_and_setup={initial_ok} no_payload_reads=true no_write_or_flush_api=true");
}
