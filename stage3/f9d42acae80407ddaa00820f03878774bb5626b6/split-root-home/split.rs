#![allow(dead_code)]
use std::{collections::{BTreeMap,BTreeSet},num::{NonZeroU32,NonZeroU64}};
use meridian_home::ordered::{Binding,Location,home::{Home,Workspace,
    catalogue::{View,split::{Pin,Source,verify}}}};
#[derive(Clone,Copy)]
struct Position{binding:Binding,next:u32}
struct Fence{control:Position,root:Position,home:Option<Position>}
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
fn without_log(mut a:Build)->Build{
    let t=&mut a.m.get_mut(&4).unwrap()[7*256..8*256];
    t.fill(0);
    for n in JOURNAL..JOURNAL+1024{a.used.remove(&n);}
    let s=&mut a.m.get_mut(&0).unwrap()[1024..2048];
    w32(s,0x5c,0);w32(s,0xe0,0);
    s[0x10c..0x150].fill(0);s[0xfd]=0;
    a.m.get_mut(&1).unwrap().fill(0);
    a.complete()
}
struct Reads{root:Build,home:Build, r:Binding,h:Binding,root_reads:usize,home_reads:usize,
             stop:usize,root_stale:bool, short:bool}
impl Reads{
    fn new(f:&Fence, count:u32, edits:u32, s:Shape, log:bool)->Self{
        let r=target(f,1,count,edits,s);
        Self{root:if log{r}else{without_log(r)},home:separate(f,1,count,edits,s),
            r:f.root.binding,h:f.home.unwrap().binding,root_reads:0,home_reads:0,
            stop:0,root_stale:false,short:false}
    }
    fn next(&self)->bool{self.stop==0||self.root_reads+self.home_reads<self.stop}
}
impl Source for Reads{
    fn sealed_root(&mut self,id:&Binding,i:u32,p:&mut Page)->bool{
        self.root_reads+=1;
        if *id!=self.r || self.root_stale || !self.next(){return false;}
        assert!(i<JOURNAL,"no ROOT journal/body read");
        if self.short{p[..512].copy_from_slice(&self.root.m[&i][..512]);return false;}
        *p=self.root.m[&i];true
    }
    fn ordered_home(&mut self,id:&Binding,i:u32,p:&mut Page)->bool{
        self.home_reads+=1;
        if *id!=self.h || !self.next(){return false;}
        assert!(!self.home.private.contains(&i),"do not read ordinary content");
        *p=self.home.m[&i];true
    }
}
struct RamWriter<'a>{r:&'a mut Reads,writes:usize,flush:usize,stage:u8,owner:meridian_home::ordered::home::output::Owner}
impl meridian_home::ordered::Exclusive for RamWriter<'_>{
    fn read(&mut self,id:&Binding,i:u32,p:&mut Page)->bool{
        if *id!=self.r.h||i>=id.blocks{return false;}
        *p=self.r.home.m.get(&i).copied().unwrap_or([0;4096]);true
    }
    fn write(&mut self,id:&Binding,i:u32,p:&Page)->bool{
        assert_eq!(*id,self.r.h,"no ROOT writes");
        assert_eq!(self.stage,3);
        assert!(i<id.blocks);
        self.writes+=1;self.r.home.m.insert(i,*p);true
    }
    fn flush(&mut self,id:&Binding)->bool{
        assert_eq!(*id,self.r.h,"no ROOT flush");
        assert_eq!(self.stage,3);
        self.flush+=1;true
    }
}
impl meridian_home::ordered::home::output::Service for RamWriter<'_>{
    fn authorize(&mut self,id:&Binding,target:&meridian_home::ordered::home::output::Target,
                 phase:meridian_home::ordered::home::output::Phase<'_>)
                 ->Option<meridian_home::ordered::home::output::Owner>{
        use meridian_home::ordered::home::output::Phase;
        if *id!=self.r.h||target.account()!=NAME||target.name()!=b"sample.txt"{return None;}
        self.stage=match (self.stage,phase){
            (0,Phase::Stage)=>1,
            (1,Phase::Resume)=>2,
            (2,Phase::Publish{previous:None,bytes:b"x",unix_seconds}) if unix_seconds==T+10=>3,
            _=>return None,
        };
        Some(self.owner)
    }
}
fn one_byte(f:&Fence,p:&Pin<'_>, ws:&mut Workspace){
    use meridian_home::ordered::home::output::{self,Mode,Target,Storage,Owner,Change};
    let mut m=Reads::new(f,0,0,Shape::Normal,false);
    let saved=m.root.m.clone();
    assert!(verify(&mut m,p,ws).is_ok());
    let h=m.h;
    let owner=Owner{uid:1000,gid:1000,session:NonZeroU64::new(900).unwrap(),
        home:p.home,creation_generation:NonZeroU32::new(100).unwrap()};
    let mut io=RamWriter{r:&mut m,writes:0,flush:0,stage:0,owner};
    let mut storage=Box::new(Storage::EMPTY);
    let mut w=output::stage(&mut io,&h,Target::new(NAME,b"sample.txt",Mode::Replace).unwrap(),&mut storage,ws).unwrap();
    assert_eq!(w.write(b"x"),Ok(1));
    let r=w.finish_detailed(&mut io,true,T+10,ws).unwrap().unwrap();
    assert_eq!(r.change,Change::Created);
    assert_eq!((r.receipt.bytes,r.version,io.writes,io.flush),(1,1,29,8));
    assert_eq!(io.r.root.m,saved);
    assert!(io.r.home.m.values().any(|page|page[0]==b'x'&&page[1..].iter().all(|&v|v==0)));
    assert!(verify(&mut m,p,ws).is_ok());
    println!("one-byte ordinary create + clean reopen on inert pages: ROOT write=0 HOME write=29 HOME flush=8");
}
fn main(){
    let f=fence(true,1,2,3);
    let mut ws=Box::new(Workspace::EMPTY);
    let view=View{root:f.root.binding,home:f.home.map(|x|x.binding),directory:12,generation:6};
    let home=Home{inode:12,generation:NonZeroU32::new(GEN+2).unwrap(),claim:NonZeroU64::new(FIRST).unwrap()};
    let p=Pin{view,home,account:NAME,record:14,generation:NonZeroU32::new(GEN+1).unwrap()};
    let mut valid=0;let mut refused=0;
    for (files,edits) in [(0,0),(1,0),(2,3),(62,1)]{
        let mut m=Reads::new(&f,files,edits,Shape::Normal,false);
        assert_eq!(verify(&mut m,&p,&mut ws),Ok(()));
        let total=m.root_reads+m.home_reads;
        println!("fixture files={files} root={} home={}",m.root_reads,m.home_reads);
        for i in 1..=total{
            m.stop=i;m.root_reads=0;m.home_reads=0;
            assert!(verify(&mut m,&p,&mut ws).is_err());
            assert_eq!(m.root_reads+m.home_reads,i);
            refused+=1;
        }
        valid+=1;
    }
    let mut m=Reads::new(&f,2,3,Shape::Normal,true);
    assert!(verify(&mut m,&p,&mut ws).is_err());assert_eq!(m.home_reads,0);refused+=1;
    for shape in [Shape::Hidden,Shape::Empty,Shape::Pending,Shape::WrongRecord,Shape::WrongHome,
        Shape::WrongClaim,Shape::BadReserved,Shape::WrongMode,Shape::Link,Shape::Directory,
        Shape::Backslash,Shape::WrongGroup,Shape::WrongOwner,Shape::ExtraUser,Shape::ExtraAccount]{
        let mut m=Reads::new(&f,1,0,shape,false);
        assert!(verify(&mut m,&p,&mut ws).is_err(),"{shape:?}");refused+=1;
    }
    for i in 0..10{
        let mut m=Reads::new(&f,2,3,Shape::Normal,false);
        let mut q=Pin{..p};
        match i {
            0=>q.view.home=None,
            1=>q.view.home.as_mut().unwrap().epoch+=1,
            2=>q.view.home.as_mut().unwrap().mount+=12,
            3=>q.view.root.fs_uuid=[9;16],
            4=>q.view.home.as_mut().unwrap().partuuid=[9;16],
            5=>q.generation=NonZeroU32::new(GEN+7).unwrap(),
            6=>q.account=b"../some",
            7=>q.home.inode+=1,
            8=>m.root_stale=true,
            _=>m.short=true,
        }
        assert!(verify(&mut m,&q,&mut ws).is_err(),"case {i}");
        if matches!(i,0|1|6){assert_eq!(m.root_reads,0);}
        if i==7 { assert!(m.home_reads > 1); } else { assert_eq!(m.home_reads,usize::from(i==2)); }
        refused+=1;
    }
    one_byte(&f,&p,&mut ws);
    println!("PASS accepted={valid} refused={refused} ROOT writes=0 HOME writes=0 flush=0 (read-only trait)");
}
