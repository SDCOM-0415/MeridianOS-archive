use core::{num::{NonZeroU32,NonZeroU64}, sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed}};
use std::sync::OnceLock;
use meridian_home::ordered::home::{output::{Mode, Owner, Storage, Previous, Target}, Home, Workspace};
use meridian_installed_root::{Deployment, Volume, SIZE};
use meridian_provider::home_provider::{
    registration::{self, Control, HomeSource, LivePublication, Publication, PublishedMount, Resident,
                   RootSource, Site, Stamp},
    Action, Device, Drive, Endpoint, Fence, Grant, HomeIo, Ledger, Lock, Mount, Observation, Session,
    Outcome, Partition, Permit, Scope, Side
};

static CASE:OnceLock<String>=OnceLock::new();
static SITE:OnceLock<Site>=OnceLock::new();
static INDEPENDENT:OnceLock<Site>=OnceLock::new();
static UNRELATED:OnceLock<[u8;SIZE]>=OnceLock::new();
static EX:OnceLock<Publication>=OnceLock::new();
static ENROLL:AtomicU32=AtomicU32::new(0);
static RETIRE:AtomicU32=AtomicU32::new(0);
static ROOT_READ:AtomicU32=AtomicU32::new(0);
static HOME_READ:AtomicU32=AtomicU32::new(0);
static REQUESTS:AtomicU32=AtomicU32::new(0);
static ROOT_OPENS:AtomicU32=AtomicU32::new(0);
static LEASE_ENDS:AtomicU32=AtomicU32::new(0);
static PROCESS_ENDS:AtomicU32=AtomicU32::new(0);
static ACTIVE_CALLS:AtomicU32=AtomicU32::new(0);
static GRANT:OnceLock<Grant>=OnceLock::new();
static CONTENT_REVISION:AtomicU32=AtomicU32::new(1);
static LATE:AtomicBool=AtomicBool::new(false);
static RESTORED:AtomicBool=AtomicBool::new(false);
static ROOT:Emitter=Emitter(1);
static HOME:Emitter=Emitter(2);
static GOOD:LivePublication=LivePublication::new(&ROOT,&HOME);
static SWAP:LivePublication=LivePublication::new(&ROOT,&HOME);
static ALIASED:LivePublication=LivePublication::new(&ROOT,&ROOT);
struct Emitter(u8);

fn case(s:&str)->bool{CASE.get().is_some_and(|x|x==s)}
fn open_case()->bool{case("open-live-control")||case("open-revoked")}
fn grant()->Grant {
    let s=SITE.get().unwrap();
    let fence=Fence{lease:1,..s.fence};
    let leader=Endpoint{pid:1001,task:1002,space:1003,principal:1004,local:1005};
    let n32=|v|NonZeroU32::new(v).unwrap();
    let n64=|v|NonZeroU64::new(v).unwrap();
    let owner=Owner{uid:1000,gid:1000,session:n64(80),
        home:Home{inode:23,generation:n32(24),claim:n64(16)},creation_generation:n32(54)};
    let session=Session{leader,children:false,pty:85,view:fence.view,inventory:fence.inventory,
        root:fence.root.mount,home:fence.home.unwrap().mount,account:90,credential:91,claim:16,owner};
    Grant{record:s.record,fence,session,deadline:100,dir:55,dir_generation:60,file:13,
        file_generation:n32(14),target:Target::new(b"fixture",b"proof.txt",Mode::Replace).unwrap()}
}
fn stamp(root:bool, n:u32)->Option<Stamp>{
    let s=SITE.get().unwrap();
    let p=EX.get().unwrap();
    if case("home-changed") && !root && LATE.load(Relaxed) { assert_eq!(CONTENT_REVISION.load(Relaxed),2); }
    if !RESTORED.load(Relaxed) {
        if (root&&case("root-missing")) || (!root&&case("home-missing")) ||
            (root&&n==2&&case("root-lost-mid")) || (!root&&n==2&&case("home-lost-mid")) ||
            (!root&&case("withdrawn")&&LATE.load(Relaxed)) { return None; }
    }
    let mut out=Stamp { approval:s.fence.approval, view:p.view, inventory:p.inventory,
        mounted:if root {p.sealed_root}else{p.writable_home}, record:&s.record };
    if !RESTORED.load(Relaxed) {
        if root&&case("wrong-record"){out.record=UNRELATED.get().unwrap();}
        if !root&&case("wrong-approval"){out.approval+=1;}
        if root&&case("wrong-view"){out.view+=1;}
        if !root&&case("wrong-inventory"){out.inventory+=1;}
        if root&&case("root-now-writable"){out.mounted.drive.read_only=false;}
        if !root&&case("home-now-readonly"){out.mounted.drive.read_only=true;}
        if !root&&case("home-lost-flush"){out.mounted.drive.durable_flush=false;}
        if root&&case("wrong-queue"){out.mounted.drive.io_generation+=1;}
        if !root&&case("wrong-epoch"){out.mounted.drive.epoch+=1;}
        if !root&&case("wrong-route"){out.mounted.drive.route+=8;}
        if root&&case("wrong-device"){out.mounted.drive.identity+=1;}
        if root&&case("wrong-gpt"){out.mounted.mount.partition.first+=8;}
        if !root&&case("wrong-fs"){out.mounted.mount.fs_uuid[0]^=1;}
        if !root&&case("wrong-mount"){out.mounted.mount.mount+=5;}
        if (!root&&case("replacement")&&LATE.load(Relaxed)) || (root&&case("torn")&&n==2) {
            out.mounted.incarnation=NonZeroU64::new(875).unwrap();
        }
    }
    Some(out)
}
impl RootSource for Emitter {
    fn sealed_root(&self)->Option<Stamp>{
        assert_eq!(self.0,1);
        stamp(true,ROOT_READ.fetch_add(1,Relaxed)+1)
    }
}
impl HomeSource for Emitter {
    fn writable_home(&self)->Option<Stamp>{
        assert_eq!(self.0,2);
        stamp(false,HOME_READ.fetch_add(1,Relaxed)+1)
    }
}
struct Disk;
struct Controller;
struct Unreachable;
impl Lock for Unreachable{
    fn observed(&mut self)->Option<(&Fence,Permit)>{ panic!("unexpected disk operation") }
    fn read(&mut self,_:Side,_:u32,_:&mut[u8])->Option<usize>{ panic!("unexpected read") }
    fn write_home(&mut self,_:&HomeIo<'_>,_:u32,_:&[u8;4096])->Option<usize>{panic!("unexpected write")}
    fn flush_home(&mut self,_:&HomeIo<'_>)->bool{panic!("unexpected flush")}
    fn isolate(&mut self){panic!("unexpected lock")}
    fn bound_root_seal(&mut self,_:&Fence)->bool{panic!("unexpected seal loan")}
    fn read_sealed_root(&mut self,_:&Fence,_:u32,_:&mut[u8;4096])->Option<usize>{panic!("unexpected seal read")}
}
impl Device for Disk {
    type Held<'a>=Unreachable;
    fn lock(&mut self)->Option<Unreachable>{
        assert!(case("open-live-control"),"no request was authorized for a device lock");
        ROOT_OPENS.fetch_add(1,Relaxed);
        None
    }
}
impl Resident for Disk {
    type Control=Controller;
    fn enroll(&mut self)->Option<Controller>{
        ENROLL.fetch_add(1,Relaxed);
        (!case("enroll-fails")).then_some(Controller)
    }
}
impl Control for Controller {
    fn enrolled(&self)->Option<&Site>{
        if case("aliased-site") {SITE.get()} else {INDEPENDENT.get()}
    }
    fn publication_witness(&self)->Option<&'static LivePublication>{
        if case("no-witness"){None}
        else if case("aliased-sources"){Some(&ALIASED)}
        else if case("switch-witness") && LATE.load(Relaxed){Some(&SWAP)}
        else {Some(&GOOD)}
    }
    fn retain(&mut self)->bool{assert!(open_case());true}
    fn held(&self)->Option<(&Fence,Permit)>{
        assert!(open_case());
        let g=GRANT.get().unwrap();let s=g.session;
        Some((&g.fence,Permit{leader:s.leader,session:s.owner.session.get(),pty:s.pty,
            account:s.account,credential:s.credential,claim:s.claim,action:Action::Open(s.leader)}))
    }
    fn release(&mut self,o:Outcome){assert!(open_case()&&o==Outcome::Aborted);assert_eq!(LEASE_ENDS.fetch_add(1,Relaxed),0);}
    fn retire(&mut self){assert_eq!(RETIRE.fetch_add(1,Relaxed),0);}
}
struct NoSession;
impl Ledger for NoSession {
    fn reserve(&mut self)->Option<Grant>{
        REQUESTS.fetch_add(1,Relaxed);
        open_case().then(grant)
    }
    fn current(&mut self)->Option<Observation<'_>>{
        assert!(open_case());
        ACTIVE_CALLS.fetch_add(1,Relaxed);
        if case("open-revoked"){ GOOD.invalidate(); }
        let g=GRANT.get().unwrap();
        Some(Observation{grant:g,serial:1,now:1,action:Action::Open(g.session.leader),data:&[]})
    }
    fn approve(&mut self,_:Option<Previous<'_>>,_:&[u8],_:u32)->bool{panic!("no process lease")}
    fn release(&mut self,lease:u64,o:Outcome){
        assert!(open_case()&&lease==1&&o==Outcome::Aborted);
        assert_eq!(PROCESS_ENDS.fetch_add(1,Relaxed),0);
    }
}
fn main(){
    CASE.set(std::env::args().nth(1).unwrap()).unwrap();
    let mut d=Deployment::decode(include_bytes!("fixture-record.v1")).unwrap();
    d.home=Some(Volume{partuuid:[23;16],fs_uuid:[25;16]});
    let record=d.encode().unwrap();
    let mut unrelated=record;unrelated[93]^=1;UNRELATED.set(unrelated).ok().unwrap();
    let m=|v:Volume,generation|Mount{partition:Partition{id:v.partuuid,first:2048,slot:1,blocks:16384},fs_uuid:v.fs_uuid,mount:generation};
    let drive=|n:u8,ro|Drive{route:0x10000+(n as u64)*8,identity:n as u64,io_generation:20+n as u64,
        epoch:1,disk:[n;16],sectors:163840,sector_bytes:512,read_only:ro,durable_flush:!ro};
    let fence=Fence{approval:7,lease:0,view:10,inventory:11,root:m(d.root,12),
        home:Some(m(d.home.unwrap(),13)),esp:None,system:drive(3,true),data:drive(4,false),scope:Scope::SeparateHome};
    SITE.set(Site{record,fence}).ok().unwrap();
    INDEPENDENT.set(Site{record,fence}).ok().unwrap();
    let expected=Publication{view:10,inventory:11,
        sealed_root:PublishedMount{mount:fence.root,drive:fence.system,incarnation:NonZeroU64::new(92).unwrap()},
        writable_home:PublishedMount{mount:fence.home.unwrap(),drive:fence.data,incarnation:NonZeroU64::new(32).unwrap()}};
    EX.set(expected).ok().unwrap();
    if case("unordered-mounts") || case("incarnation-alias") {
        let mut invalid=expected;
        if case("unordered-mounts") {
            invalid.writable_home.mount.mount=9;
            let bad=Site{record,fence:Fence{home:Some(invalid.writable_home.mount),..fence}};
            assert!(registration::register(&bad,NoSession,Disk,&invalid).is_none());
        }else{
            invalid.writable_home.incarnation=invalid.sealed_root.incarnation;
            assert!(registration::register(SITE.get().unwrap(),NoSession,Disk,&invalid).is_none());
        }
        assert_eq!(ENROLL.load(Relaxed),0);
    }
    if open_case(){ GRANT.set(grant()).ok().unwrap(); }
    let result=registration::register(SITE.get().unwrap(),NoSession,Disk,EX.get().unwrap());
    let okay=["good","unordered-mounts","incarnation-alias","switch-witness","withdrawn","replacement","home-changed","explicit-veto","open-live-control","open-revoked"].iter().any(|s|case(s));
    assert_eq!(result.is_some(),okay);
    if let Some(mut p)=result {
        let later_lost=case("switch-witness")||case("withdrawn")||case("replacement")||case("explicit-veto");
        let mut storage=Storage::EMPTY;
        let mut work=Workspace::EMPTY;
        assert!(p.stage(&mut storage,&mut work).is_err());
        assert_eq!(REQUESTS.load(Relaxed),1);
        if open_case(){
            assert_eq!(ROOT_OPENS.load(Relaxed),u32::from(case("open-live-control")));
            assert_eq!(ACTIVE_CALLS.load(Relaxed),1);
            assert_eq!(LEASE_ENDS.load(Relaxed),1);
            assert_eq!(PROCESS_ENDS.load(Relaxed),1);
            p.retire();
            assert_eq!(RETIRE.load(Relaxed),1);
            assert!(registration::register(SITE.get().unwrap(),NoSession,Disk,&expected).is_none());
            assert_eq!(ENROLL.load(Relaxed),1);
            println!("{} existing grant withheld/aborted, disk-lock attempts={}",CASE.get().unwrap(),ROOT_OPENS.load(Relaxed));
            return;
        }
        LATE.store(true,Relaxed);
        if case("home-changed"){ CONTENT_REVISION.store(2,Relaxed); }
        if case("explicit-veto"){ GOOD.invalidate(); }
        assert!(p.stage(&mut storage,&mut work).is_err());
        assert_eq!(REQUESTS.load(Relaxed),if later_lost{1}else{2});
        if later_lost {
            LATE.store(false,Relaxed);RESTORED.store(true,Relaxed);
            assert!(p.stage(&mut storage,&mut work).is_err());
            assert_eq!(REQUESTS.load(Relaxed),1);
        }
        assert!(registration::register(SITE.get().unwrap(),NoSession,Disk,&expected).is_none());
        p.retire();p.retire();
    }
    RESTORED.store(true,Relaxed);
    assert!(registration::register(SITE.get().unwrap(),NoSession,Disk,&expected).is_none());
    assert_eq!(ENROLL.load(Relaxed),1);
    assert_eq!(RETIRE.load(Relaxed),u32::from(!case("enroll-fails")));
    println!("{} root_samples={} home_samples={} ledger_probes={} enroll=1 retired={}",
        CASE.get().unwrap(),ROOT_READ.load(Relaxed),HOME_READ.load(Relaxed),REQUESTS.load(Relaxed),RETIRE.load(Relaxed));
}
