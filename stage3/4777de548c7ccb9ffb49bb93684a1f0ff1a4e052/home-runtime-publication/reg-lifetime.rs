#[cfg(os_home_split_root)]
mod lifetime_proof {
    use super::*;
    use crate::home_provider::{Endpoint, Scope, Partition};
    use core::cell::Cell;

    fn nz(n:u64)->NonZeroU64 { NonZeroU64::new(n).unwrap() }
    fn fixture()->(Site, Publication) {
        let drive=|id:u8, ro| Drive{route:u64::from(id),identity:u64::from(id)+20,
            io_generation:u64::from(id)+40,epoch:0,disk:[id;16],sectors:2048,
            sector_bytes:512,read_only:ro,durable_flush:!ro};
        let mount=|id:u8| Mount{partition:Partition{id:[id;16],slot:1,first:40,blocks:8},
            fs_uuid:[id+10;16],mount:u64::from(id)};
        let fence=Fence{approval:1,view:2,inventory:3,root:mount(4),home:Some(mount(5)),
                        esp:None,system:drive(6,true),data:drive(7,false),lease:19,
                        scope:Scope::SeparateHome};
        let p=Publication{view:2,inventory:3,
            sealed_root:PublishedMount{mount:fence.root,drive:fence.system,incarnation:nz(100)},
            writable_home:PublishedMount{mount:fence.home.unwrap(),drive:fence.data,incarnation:nz(101)}};
        // Inert bytes intentionally cannot be a deployment. The private
        // checker is exercised without attempting Station or registration.
        (Site{record:[0;meridian_installed_root::SIZE],fence},p)
    }

    #[derive(Default)]
    struct Count { seen:Cell<u32>, released:Cell<u32>, retired:Cell<u32>, grants:Cell<u32> }
    struct FakeControl<'a> {
        site:&'a Site, p:Cell<Option<Publication>>, held:Cell<Option<Permit>>, counts:&'a Count,
        f:Fence, restore:Option<Publication>,
    }
    impl Control for FakeControl<'_> {
        fn enrolled(&self)->Option<&Site>{Some(self.site)}
        fn publication(&self)->Option<Publication>{
            self.counts.seen.set(self.counts.seen.get()+1);self.p.get()
        }
        fn retain(&mut self)->bool{panic!("no reservation is issued by this proof")}
        fn held(&self)->Option<(&Fence,Permit)>{Some((&self.f,self.held.get()?))}
        fn release(&mut self,_:Outcome){
            assert!(self.held.take().is_some());
            self.counts.released.set(self.counts.released.get()+1);
            if self.restore.is_some(){self.p.set(self.restore);}
        }
        fn retire(&mut self){
            assert!(self.held.get().is_none());
            self.counts.retired.set(self.counts.retired.get()+1);
        }
    }
    struct NoGrant<'a>(&'a Count);
    impl Ledger for NoGrant<'_>{
        fn reserve(&mut self)->Option<Grant>{None}
        fn current(&mut self)->Option<Observation<'_>>{None}
        fn approve(&mut self,_:Option<Previous<'_>>,_:&[u8],_:u32)->bool{panic!("no publish")}
        fn release(&mut self,lease:u64,_:Outcome){
            assert_eq!(lease,20);
            self.0.grants.set(self.0.grants.get()+1);
        }
    }
    fn state<'a>(site:&'a Site, obs:&'a Site, p:&'a Publication, counts:&'a Count,
                 held:bool) -> Registered<'a,NoGrant<'a>,FakeControl<'a>> {
        // Only private bookkeeping: no real deployment or writer.
        let leader=Endpoint{pid:1,task:2,space:3,principal:4,local:5};
        let pin=Permit{leader,session:6,pty:7,account:8,credential:9,claim:10,action:Action::Open(leader)};
        let active=held.then_some(pin);
        Registered{site,publication:p,ledger:NoGrant(counts),control:FakeControl{site:obs,
            p:Cell::new(Some(*p)),held:Cell::new(active),counts,f:Fence{lease:20,..site.fence},restore:None},
            high:20, active,lost:false,retired:false}
    }
    #[test]
    fn revocation() {
        let (site,p)=fixture();
        let (other,_)=fixture();
        assert!(!site.valid());
        assert!(p.matches(&site));
        for i in 0..13 {
            for open in [false,true] {
                let c=Count::default();
                let mut g=state(&site,&other,&p,&c,open);
                assert!(g.live());
                let mut q=p;
                match i {
                    0=>(),
                    1=>q.sealed_root.incarnation=nz(200),
                    2=>q.writable_home.incarnation=nz(200),
                    3=>q.writable_home.drive.io_generation+=1,
                    4=>q.sealed_root.drive.epoch+=1,
                    5=>q.writable_home.drive.identity+=1,
                    6=>q.writable_home.mount.mount+=1,
                    7=>core::mem::swap(&mut q.sealed_root,&mut q.writable_home),
                    8=>q.view+=1,
                    9=>q.inventory+=1,
                    10=>q.writable_home.drive.durable_flush=false,
                    11=>q.writable_home.mount.partition.id[0]^=1,
                    _=>q.writable_home.mount.fs_uuid[0]^=1,
                }
                g.control.p.set((i!=0).then_some(q));
                assert!(!g.live());
                g.control.p.set(Some(p));
                let reads=c.seen.get();
                assert!(!g.live());
                assert_eq!(c.seen.get(),reads);
                if open { assert_eq!(c.released.get(),0); }
                drop(g);
                assert_eq!((c.retired.get(),c.released.get(),c.grants.get()),(1,open as u32,open as u32));
            }
        }
        std::println!("13 changes × idle/held = 26 permanent revocations; old holder cleanup exactly once");
    }
    #[test]
    fn releases() {
        let (site,p)=fixture();
        let (other,_)=fixture();
        for lost in [false,true]{
            let c=Count::default();
            let mut g=state(&site,&other,&p,&c,true);
            assert!(g.live());
            if lost {
                // Loss must be noticed before release can alter the
                // observation. The slot still belongs to the old owner.
                g.control.p.set(None);
                g.control.restore=Some(p);
            }
            g.release(20,Outcome::Aborted);
            assert_eq!(g.live(),!lost);
            g.release(20,Outcome::Aborted);
            assert_eq!((c.released.get(),c.grants.get(),c.retired.get()),(1,1,lost as u32));
            drop(g);
            assert_eq!((c.released.get(),c.grants.get(),c.retired.get()),(1,1,1));
        }
        let c=Count::default();
        assert!(!state(&site,&site,&p,&c,false).live());
        let mut q=p;
        q.sealed_root.incarnation=q.writable_home.incarnation;
        assert!(!q.matches(&site));
        std::println!("ordinary release preserves published view; lost release retires original once; aliased source and reused incarnation rejected");
    }
}
