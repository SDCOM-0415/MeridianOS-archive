use std::num::{NonZeroU32, NonZeroU64 as S};
use first_account::{Deployment, Home, HomeLocation, Mount, Name, View, Volume, CATALOGUE, DIRECTORY};
use logind::{Account, Binding, BrokerV1, Challenge, Event, Identity, Lookup, PasswordRef, Request,
    Result, Service, Session, SessionState, Unavailable, Verification};

fn id(x:u64)->S { S::new(x).unwrap() }
fn request_equal(a:Request,b:Request) { assert!(a==b); }

struct Test {
    binding: Binding, account:Account, mode:u8, delay:u64, now:u64, pending:u64,
    reads:usize, captures:usize, ready:usize, released:usize, submitted:usize, checked:usize,
    captured:Option<(Request,u64)>,
}
impl BrokerV1 for Test {
    fn binding(&self)->Result<Binding> {Ok(self.binding)}
    fn ticks(&self)->Result<u64>{Ok(self.now)}
    fn ready(&mut self,b:&Binding,bytes:&[u8])->Result<()>{
        assert!(*b==self.binding); assert_eq!(bytes,b"ready-v1"); self.ready+=1; Ok(())
    }
    fn control(&mut self,_:&mut[u8;64])->Result<Option<usize>>{self.reads+=1; Ok(None)}
    fn capture(&mut self, r:Request, end:u64, out:&mut[u8;24])->Result<Option<usize>>{
        self.captures+=1;
        assert_eq!(end,self.pending);
        assert_eq!(r.service,self.binding.service);
        assert_eq!(r.sequence.get(),1);
        self.captured=Some((r,end));
        if self.mode==1 {return Ok(None);}
        self.now=self.now.checked_add(self.delay).unwrap();
        if self.now>=end || self.mode==5 {return Err(Unavailable);}
        out[..5].copy_from_slice(b"guest");
        Ok(Some(5))
    }
    fn lookup(&self,r:Request,n:Name)->Result<Lookup>{
        request_equal(r,self.captured.unwrap().0);
        assert_eq!(n,self.account.name);
        Ok(if self.mode==6 {Lookup::Locked} else {Lookup::Enabled(self.account)})
    }
    fn login_password(&self,r:Request,_:S)->Result<Option<PasswordRef>>{
        request_equal(r,self.captured.unwrap().0);
        Ok(Some(PasswordRef{attrs:CATALOGUE,owner_claim:self.account.claim,revision:id(5)}))
    }
    fn submit(&mut self,c:&Challenge)->Result<()>{
        let (r,end)=self.captured.unwrap();
        request_equal(c.request,r); assert_eq!(c.deadline,end);
        assert!(self.now<end); self.submitted+=1;
        if self.mode==7 {return Err(Unavailable);}
        if self.mode==3 {self.now=end;}
        if self.mode==4 {self.now-=self.delay+1;}
        Ok(())
    }
    fn check(&mut self,c:&Challenge)->Result<Verification>{
        let (r,end)=self.captured.unwrap();
        request_equal(c.request,r); assert_eq!(c.deadline,end);
        assert!(self.now<end); self.checked+=1; Ok(Verification::Denied)
    }
    fn redeem(&mut self,_:&Challenge)->Result<Option<Session>>{panic!("never grants authority")}
    fn state(&self,_:&Session)->Result<SessionState>{panic!("no sessions")}
    fn release(&mut self,r:Request)->Result<()>{
        request_equal(r,self.captured.unwrap().0); self.released+=1; Ok(())
    }
}
fn make(layout:u8,hz:u32,start:u64,delay:u64,mode:u8)->(Deployment,Test){
    let root=Volume{partuuid:[1;16],fs_uuid:[2;16]};
    let home=if layout==1 {None} else {Some(Volume{partuuid:[3;16],fs_uuid:[4;16]})};
    let d=Deployment{root,home};
    let m=|volume,mount_generation| Mount{volume,view_generation:id(10),mount_generation:id(mount_generation)};
    let b=Binding{service:id(2),terminal:id(3),view:View{root:m(root,11),
        home:home.map_or(HomeLocation::InRoot,|h|HomeLocation::Mounted(m(h,12)))},
        tick_hz:NonZeroU32::new(hz).unwrap()};
    let claim=id(4);
    let a=Account{attrs:CATALOGUE,name:Name::parse(b"guest").unwrap(),claim,revision:id(6),
        identity:Identity{uid:1000,gid:1000,extra:[0;7],umask:0o077,children:false},home:Home{attrs:DIRECTORY,claim}};
    (d,Test{binding:b,account:a,mode,delay,now:start,pending:start.checked_add(u64::from(hz)*30).unwrap_or(u64::MAX),
        reads:0,captures:0,ready:0,released:0,submitted:0,checked:0,captured:None})
}
fn main(){
    let mut cases=0;
    for layout in 1..=2 {for hz in [1,100,u32::MAX] {for start in [5,100_000] {
        let span=u64::from(hz)*30;
        for (mode,delay,first,second,submit,check,release) in [
            (0,span-1,Event::Checking,Some(Event::Denied),1,1,1),
            (1,0,Event::Idle,None,0,0,0),
            (2,span,Event::Failed,None,0,0,1),
            (2,span+1,Event::Failed,None,0,0,1),
            (3,1,Event::Checking,Some(Event::Denied),1,0,1),
            (4,1,Event::Checking,Some(Event::Failed),1,0,1),
            (5,0,Event::Failed,None,0,0,1),
            (6,2,Event::Denied,None,0,0,1),
            (7,2,Event::Failed,None,1,0,1),
        ] {
            let (d,mut b)=make(layout,hz,start,delay,mode);
            {
                let mut s=Service::open(d,Some(&mut b)).unwrap();
                assert_eq!(s.poll(),first);
                if let Some(event)=second {assert_eq!(s.poll(),event);}
            }
            assert_eq!((b.ready,b.captures,b.submitted,b.checked,b.released),(1,1,submit,check,release));
            cases+=1;
        }
        for start in [u64::MAX-span, u64::MAX-span+1] {
            let (d,mut b)=make(layout,hz,start,0,0);
            assert!(Service::open(d,Some(&mut b)).is_err());
            assert_eq!((b.ready,b.captures,b.submitted,b.released),(0,0,0,0));
            cases+=1;
        }
    }}}
    assert_eq!(cases,132);
    println!("{} host cases: original absolute capture deadline equals submit/check; no grants; expiry/rollback/empty/cleanup boundaries checked",cases);
}
