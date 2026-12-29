//! Single-threaded Linux test. No firmware, system deployment or credentials.
//! One case per process: all production global states start at their defaults.
#![allow(dead_code,unused_attributes)]
use std::{cell::{Cell,UnsafeCell,RefCell},ffi::{c_char,c_void,CStr},mem::size_of,ptr};
#[path="src/kernel/ipc.rs"] mod native_ipc;
#[path="src/kernel/ext4_probe.rs"] mod ext4;
#[path="src/boot/installed/reader.rs"] mod reader;
#[path="src/kernel/installed_mount_trace.rs"] mod installed_mount_trace;
#[path="src/kernel/native_abi.rs"] mod native_values;
#[path="src/kernel/init_values.rs"] mod values;
#[path="src/resources/installed_pins.rs"] mod pins;
use native_values::{wire,Plan};
use pins::PINS;
use reader::fixture;
use values::{Owner,Epoch,Identity,Digest,Request,Perform};
use installed_mount_trace as trace;
#[derive(Copy,Clone,PartialEq,Debug,Default)]
enum Stage {#[default] Idle, Bind, Read, Send, Receive, Stop, Poll, Wait }
#[derive(Copy,Clone,PartialEq,Debug,Default)]
enum Fault {
    #[default] Normal, FirstPending,FirstCheck,SecondPending,SecondCheck,
    AfterRead,SendBefore,SendDuring,ReadRevoke,ReadIo,SendIo,RecvIo,
    BindTimeout,Margin,BlockedEarly,PerCall,PerPage,
}
#[derive(Default,Copy,Clone)]
struct Sim {
    b:bool,batch:bool,measuring:bool,supervisor:bool,revoked:bool,retired:bool,
    units:u32,calls:u32,runs:u32,pages:u32,samples:u32,hold:u32,clock_count:u32,
    now:u64,first_end:u64,begin:u64,sent_at:u64,received_at:u64,
    stage:Stage,fault:Fault,
    task:u64,key:usize,woke:bool,
    address:u64,capacity:u32,
    reads:u32,sends:u32,ready:u32,copy_read:u32,errors:u32,
}
thread_local! {
    static S:Cell<Sim>=Cell::new(Sim::default());
    static LOG:RefCell<String>=const {RefCell::new(String::new())};
}
fn sim()->Sim{S.with(Cell::get)}
fn bump(f:impl FnOnce(&mut Sim)){S.with(|x|{let mut s=x.get();f(&mut s);x.set(s);});}
fn is_b()->bool {sim().b}
fn invariant()->!{panic!("unexpected invariant")}
fn log(text:&str){LOG.with(|l|l.borrow_mut().push_str(text))}
#[no_mangle]unsafe extern "C" fn os_log(s:*const c_char){log(CStr::from_ptr(s).to_str().unwrap())}
#[no_mangle]extern "C" fn os_log_uint(n:u64){log(&n.to_string())}
#[no_mangle]extern "C" fn os_log_char(c:c_char){log(&(c as u8 as char).to_string())}
#[no_mangle]unsafe extern "C" fn os_panic(s:*const c_char)->!{panic!("{:?}",CStr::from_ptr(s))}
#[no_mangle]extern "C" fn os_scheduler_service_context_v1()->bool{sim().supervisor && sim().hold==0}
#[no_mangle]extern "C" fn os_thread_can_park_v1()->bool{sim().hold==1}
#[no_mangle]extern "C" fn os_scheduler_process_live_v1(task:u64)->bool{
    task==11 || (task==12 && !sim().revoked)
}
#[no_mangle]extern "C" fn os_preempt_disable_v1()->bool {bump(|s|s.hold+=1);true}
#[no_mangle]extern "C" fn os_preempt_enable_v1()->bool {bump(|s|s.hold-=1);true}
#[no_mangle]extern "C" fn os_installed_mount_window_v1(_:bool)->u8 {
    assert_eq!(sim().hold,0); 0 // no hardware NOTIFY claim, unknown
}
#[no_mangle]extern "C" fn os_ticks()->u64{
    bump(|s|{
        s.clock_count+=1;
        if s.stage==Stage::Read && ((s.fault==Fault::FirstCheck && s.clock_count==3)
            || (s.fault==Fault::SecondCheck && s.clock_count==6)) {
            s.now=s.first_end;
        }
    });
    sim().now
}
fn charge_sample(){
    if matches!(sim().fault,Fault::PerCall|Fault::PerPage){return;}
    bump(|s|match s.stage {
        Stage::Bind=>s.now+=if s.fault==Fault::BindTimeout{100}else{5},
        Stage::Read=>match s.fault{
            Fault::SecondPending=>s.now=s.first_end,
            Fault::SecondCheck|Fault::SendBefore|Fault::AfterRead=>s.now=s.first_end-1,
            Fault::ReadRevoke=>s.revoked=true,
            Fault::Margin=>s.now+=50,
            _=>s.now+=36,
        },
        Stage::Send=>match s.fault{
            Fault::SendDuring=>s.now=s.first_end,
            Fault::Margin=>s.now+=44,
            _=>s.now+=30,
        },
        Stage::Receive=>s.now+=20,
        _=>invariant(),
    })
}
extern "C" {
    fn SHA256(data:*const u8,len:usize,out:*mut u8)->*mut u8;
    fn mrd_storage_entry_v1(entry:*const wire::Entry,len:u32)->u32;
    fn os_ipc_register_v1()->Token;
}
#[repr(C)]struct Token {id:u64,status:u32,reserved:u32}
#[no_mangle]unsafe extern "C" fn os_installed_sha256_v1(data:*const u8,n:u32,out:*mut [u8;32])->bool{
    assert_eq!(n,4096);
    !SHA256(data,n as usize,out.cast()).is_null()
}
#[repr(C)]#[derive(Clone,Copy,PartialEq)]
struct Space {owner:*const c_void,token:u64}
static SPACE:[u8;2]=[0,1];
fn sealed(i:usize,token:u64)->Space {Space{owner:ptr::addr_of!(SPACE[i]).cast(),token}}
#[derive(Clone,Copy)]struct Record {worker:u32}
#[derive(Clone,Copy)]struct Grant{
    init:Identity,worker:Identity,local:wire::Handles,
    reader:u64,ready_recv:u64,stop_send:u64,role:u32,
}
#[derive(Clone,Copy)]struct Ticket{serial:u64,init:Identity,n:usize}
#[derive(Clone,Copy)]struct Member{identity:Identity,ready:u32,children:[u64;3]}
#[derive(Clone,Copy)]struct Source{write:Option<Perform>}
mod process {
    use super::*;
    #[path="../src/kernel/installed_child_io.rs"] pub(super) mod io;
    pub(super) struct Workers{
        io:io::State,pub(super) source:Option<Source>,pub(super) jobs:[Option<Grant>;3],
    }
    pub(super) const EMPTY:Workers=Workers{io:io::State::EMPTY,source:None,jobs:[None;3]};
    pub(super) fn open(){unsafe{assert!(io::register());assert!(!io::register());}}
    pub(super) fn poll(){io::poll()}
}
struct First {member:Option<Member>,workers:process::Workers}
struct Store {first:First}
struct Bsp(UnsafeCell<Store>);
// Test binary has one thread and does not expose state to other processes.
unsafe impl Sync for Bsp {}
static BSP:Bsp=Bsp(UnsafeCell::new(Store{first:First{member:None,workers:process::EMPTY}}));
const EPOCH:Epoch=Epoch{view:1,inventory:2};
fn role(n:usize)->u32{[6,3,5][n]}
fn number(r:u32)->usize{[6,3,5].iter().position(|&x|x==r).unwrap()}
fn ok(value:u64)->wire::Reply{wire::Reply{status:0,value}}
fn err(code:u32)->wire::Reply{wire::Reply{status:code.into(),value:0}}
struct Guard {task:u64,supervisor:bool}
impl Guard {
    fn enter()->Option<Self>{
        assert_eq!(sim().hold,0);
        assert!(os_preempt_disable_v1());
        Some(Self{task:sim().task,supervisor:sim().supervisor})
    }
    fn store(&mut self)->&mut Store {assert_eq!(sim().hold,1);unsafe{&mut *BSP.0.get()}}
    fn bound(&self)->Option<Record>{(self.task==12).then_some(Record{worker:6})}
}
impl Drop for Guard{fn drop(&mut self){assert_eq!(sim().hold,1);assert!(os_preempt_enable_v1());}}
fn live(s:&mut Store,n:usize)->Option<Grant>{
    let g=(*s.first.workers.jobs.get(n)?)?;
    (n==0 && !sim().revoked && !sim().retired && g.worker.epoch==EPOCH && g.init==s.first.member.as_ref()?.identity
        && g.worker.digest==Digest(PINS[4].1) && g.init.digest==Digest(PINS[2].1)
        && g.worker.owner.pid==s.first.member.as_ref()?.children[n]).then_some(g)
}
fn mapped(_s:&Store,g:Grant)->Option<Space>{
    (g.role==6 && g.worker.owner.task==12 && g.worker.owner.space==22).then(||sealed(1,22))
}
unsafe fn os_scheduler_installed_console_v1()->bool {sim().supervisor && sim().hold==1}
unsafe fn os_scheduler_installed_parked_v1(task:u64,space:Space,queue:*const c_void)->bool {
    let s=sim();
    s.supervisor && s.task==task && s.key==queue as usize && !queue.is_null() && !s.woke &&
        space==match task {11=>sealed(0,21),12=>sealed(1,22),_=>return false}
}
// Stub only the isolated process fixture's view lease, never the production
// reader's exported C function. Reader epoch must stay unpublished throughout.
unsafe fn os_installed_storage_committed_v1(epoch:Epoch)->bool {
    sim().supervisor && sim().hold==1 && !sim().retired && !sim().revoked && epoch==EPOCH
}
#[no_mangle]unsafe extern "C" fn os_user_space_installed_output_v1(
    space:Space,task:u64,kind:u32,queue:*const c_void,address:u64,capacity:u32,n:u32,src:*const u8
)->bool {
    let s=sim();
    assert!(os_scheduler_installed_parked_v1(task,space,queue));
    assert_eq!(s.hold,1);
    assert_eq!(kind,if task==11{4}else{6});
    assert_eq!((address,capacity),(s.address,s.capacity));
    assert!(n<=capacity && capacity<=184 && address!=0);
    if n!=0 {
        assert!(!src.is_null());
        if n==184 {bump(|s|s.copy_read+=1);}
        ptr::copy_nonoverlapping(src,address as *mut u8,n as usize);
    } else { assert!(src.is_null()); }
    true
}
fn read(space:Space,address:u64,n:usize)->Option<[u8;256]>{
    let s=sim();
    if space!=sealed(1,22) || address==0 || address!=s.address || n!=s.capacity as usize || n>256{return None;}
    let mut data=[0;256];
    data[..n].copy_from_slice(unsafe{std::slice::from_raw_parts(address as *const u8,n)});
    Some(data)
}
unsafe extern "C" fn note_error(q:*const Request)->values::Answer{
    assert!((*q).op==wire::WRITE && (*q).subject==2 && (*q).identity.owner.task==12);
    bump(|s|s.errors+=1);
    values::Answer{status:0,value:(*q).bytes.into(),data:[0;64]}
}
const PARK_WAKE:u32=0;
unsafe fn os_thread_wake_v1(task:u64,queue:*const c_void,all:bool)->bool {
    let s=sim();
    assert!(!all && s.supervisor && s.task==task && s.key==queue as usize && !s.woke);
    bump(|s|s.woke=true);
    true
}
unsafe fn os_thread_park_v1(key:*const c_void,end:u64)->u32{
    assert_eq!(end,u64::MAX);
    let w=sim();
    assert!(!w.supervisor && w.hold==1 && !key.is_null());
    trace::os_installed_mount_park_v1(w.now,true);
    bump(|s|{
        s.key=key as usize;s.woke=false;s.supervisor=true;s.hold=0;
        match s.stage{
            Stage::Read if s.fault==Fault::FirstPending=>s.now=s.first_end,
            Stage::Read=>s.now+=4,
            Stage::Send=>s.now+=1,
            _=>(),
        }
    });
    process::poll();
    let c=sim();
    assert!(c.supervisor && c.hold==0 && c.woke);
    bump(|s|{s.key=0;s.hold=1;s.supervisor=false;s.woke=false;});
    PARK_WAKE
}

fn enter(stage:Stage,task:u64,c:wire::Call){
    bump(|s|{s.stage=stage;s.clock_count=0;s.units=0;s.task=task;s.supervisor=false;
        s.address=c.b;s.capacity=c.c as u32;});
}
fn state_ready()->u32 {unsafe{(*BSP.0.get()).first.member.as_ref().unwrap().ready}}
fn parent_receipt(){
    assert_eq!(fixture::phase(),(1,true,false));
    assert_eq!(state_ready(),0);
    let mut buf=[0u8;64];
    let call=wire::Call::new(wire::RECV,5,buf.as_mut_ptr() as u64,64,500);
    enter(Stage::Receive,11,call);
    let r=process::io::parent_io(&mut Guard::enter().unwrap(),0,&native_values::os_native_decode_v1(call),&[0;256]);
    if sim().fault==Fault::RecvIo {
        assert_eq!((r.status,r.value),(u64::from(wire::IO),0));
        assert_eq!(state_ready(),0);
        assert!(sim().retired && buf==[0;64]);
        return;
    }
    assert_eq!((r.status,r.value),(0,8));
    assert_eq!(&buf[..8],b"ready-v1");
    assert_eq!(state_ready(),1);
    assert_eq!(fixture::phase(),(1,false,true));
    bump(|s|{s.ready=1;s.received_at=s.now;});
    let mut data=[0u8;256];
    data[..7].copy_from_slice(b"stop-v1");
    let call=wire::Call::new(wire::SEND,6,data.as_ptr() as u64,7,0);
    enter(Stage::Stop,11,call);
    let r=process::io::parent_io(&mut Guard::enter().unwrap(),0,&native_values::os_native_decode_v1(call),&data);
    assert_eq!((r.status,r.value),(0,7));
}
#[no_mangle]
unsafe extern "C" fn mrd_storage_call_v1(call:*const wire::Call)->wire::Reply{
    let c=*call;
    let p=native_values::os_native_decode_v1(c);
    assert_eq!(p.status,0);
    let stage=match p.operation{
        wire::READ if p.bytes==160=>{
            assert_eq!(p.deadline,sim().now+100);
            Stage::Bind
        }
        wire::READ=>{
            assert_eq!(p.deadline,sim().now+100);
            assert_eq!(p.bytes,184);
            bump(|s|{s.reads+=1;s.begin=s.now;s.first_end=p.deadline;
                if s.fault==Fault::BlockedEarly{s.now=s.first_end;}});
            Stage::Read
        },
        wire::SEND=>{bump(|s|s.sends+=1);Stage::Send},
        wire::RECV if p.deadline!=0=>{
            assert!(sim().sent_at!=0);
            parent_receipt();
            Stage::Wait
        }
        wire::RECV=>Stage::Poll,
        _=>Stage::Idle,
    };
    enter(stage,12,c);
    let mut g=Guard::enter().unwrap();
    let answer=match p.operation{
        wire::PID=>ok(2),
        wire::TICKS=>{
            process::io::sampled(&mut g);
            if sim().fault==Fault::AfterRead && sim().copy_read==1 {bump(|s|s.now=s.first_end);}
            let now=os_ticks();
            trace::clock(now);
            ok(now)
        },
        _=>process::io::dispatch(&mut g,c,p),
    };
    drop(g);
    assert!(native_values::os_native_reply_valid_v1(c,answer));
    if stage==Stage::Send && answer.status==0 {bump(|s|s.sent_at=s.now);}
    answer
}
fn install_mock_process(){
    let actor=|i:u64,hash:[u8;32]|{
        let t=unsafe{os_ipc_register_v1()};
        assert_eq!((t.status,t.reserved),(0,0));
        let owner=Owner{pid:i,task:10+i,space:20+i,principal:t.id};
        Identity{owner,epoch:EPOCH,generation:i,uid:995+i as u32,gid:995+i as u32,digest:Digest(hash)}
    };
    let init=actor(1,PINS[2].1);
    let worker=actor(2,PINS[4].1);
    let grant=Grant{init,worker,local:local(),reader:1,ready_recv:5,stop_send:6,role:6};
    let s=unsafe{&mut *BSP.0.get()};
    s.first.member=Some(Member{identity:init,ready:0,children:[2,0,0]});
    s.first.workers.jobs[0]=Some(grant);
    s.first.workers.source=Some(Source{write:Some(note_error)});
}
fn local()->wire::Handles {wire::Handles{input:0,output:0,error:2,send:3,recv:4}}
fn main(){
    let args=std::env::args().collect::<Vec<_>>();
    assert_eq!(args.len(),4);
    use Fault::*;
    let fault=match args[3].as_str(){
        "normal"=>Normal,"first-pending"=>FirstPending,"first-check"=>FirstCheck,
        "second-pending"=>SecondPending,"second-check"=>SecondCheck,
        "after-read"=>AfterRead,"send-before"=>SendBefore,"send-during"=>SendDuring,
        "read-revoke"=>ReadRevoke,"read-io"=>ReadIo,"send-io"=>SendIo,"recv-io"=>RecvIo,
        "bind-timeout"=>BindTimeout,"margin"=>Margin,"blocked-early"=>BlockedEarly,
        "per-call"=>PerCall,"per-page"=>PerPage,
        _=>panic!("unknown case"),
    };
    bump(|s|{s.fault=fault;s.b=args[1]=="B";s.batch=args[2]=="batch";s.supervisor=true;});
    process::open();
    fixture::arm_test();
    install_mock_process();
    #[repr(align(16))]struct Entry([u8;96]);
    let mut entry=Entry([0;96]);
    let arg=b"\x01\0\x16\0\x01\0\0\0\x0c\0/sbin/mountd";
    let b=native_values::Binding{pid:2,tick_hz:100,reserved:0,handles:local()};
    let prepared=unsafe{native_values::os_native_prepare_v1(b,arg.as_ptr(),arg.len() as u32,entry.0.as_mut_ptr(),96)};
    assert_eq!((prepared.status,prepared.argc,prepared.bytes),(0,1,86));
    let exit=unsafe{mrd_storage_entry_v1(entry.0.as_ptr().cast(),86)};
    let s=sim();
    assert!(s.hold==0 && s.key==0);
    assert_eq!(state_ready(),s.ready);
    trace::os_installed_mount_failure_v1();
    let trace=LOG.with(|l|l.borrow().clone());
    let data=trace.lines().next().map(|line|line.strip_prefix("INSTALLED QA: first mount ").unwrap()
        .split_whitespace().map(|f|f.parse::<u32>().unwrap()).collect::<Vec<_>>()).unwrap_or_default();
    let (expected_exit,samples,copy,sends,ready,tag):(u32,u32,u32,u32,u32,&[u32])=match fault {
        Normal|Margin=>(0,4,1,1,1,&[]),
        PerCall if s.batch=>(0,4,1,1,1,&[]),
        PerCall|PerPage if s.b=>(6,2,0,0,0,&[2,1,7,1,6]),
        PerCall|PerPage=>(11,3,1,1,0,&[]),
        BindTimeout=>(6,1,0,0,0,&[1,1,7,1,6]),
        BlockedEarly=>(6,1,0,0,0,&[2,1,1,0,0]),
        FirstPending=>(6,1,0,0,0,&[2,1,4,1,0]),
        FirstCheck=>(6,1,0,0,0,&[2,1,5,1,0]),
        SecondPending=>(6,2,0,0,0,&[2,1,7,1,6]),
        SecondCheck=>(6,2,0,0,0,&[2,1,8,1,6]),
        AfterRead=>(6,2,1,0,0,&[2,3,9,1,6]),
        ReadRevoke=>(7,2,0,0,0,&[2,2,7,1,6]),
        ReadIo=>(7,2,0,0,0,&[2,2,8,1,5]),
        SendBefore=>(11,2,1,1,0,&[]),
        SendDuring|SendIo=>(11,3,1,1,0,&[]),
        RecvIo=>(9,4,1,1,0,&[]),
    };
    assert_eq!((exit,s.samples,s.copy_read,s.sends,s.ready),(expected_exit,samples,copy,sends,ready),"{fault:?}: {trace}");
    assert_eq!(s.reads,u32::from(fault!=BindTimeout));
    assert_eq!(s.retired,matches!(fault,ReadIo|SendIo|RecvIo));
    assert_eq!(s.sent_at>0,ready==1 || fault==RecvIo);
    if tag.is_empty(){assert!(trace.is_empty());}
    else{
        assert_eq!(data.len(),8,"{fault:?}: {trace}");
        assert_eq!(&data[..5],tag,"{fault:?}: {trace}");
        if fault==BlockedEarly {assert_eq!(&data[5..],&[7,0,0]);}
        else {
            let d=if fault==FirstPending{7}else if fault==BindTimeout{1}else{2};
            assert_eq!(&data[5..],&[1,1,d]);
            assert!(trace.ends_with(&format!("INSTALLED QA: mount split 1 {d}\n")));
        }
    }
    if matches!(fault,Normal|Margin|PerCall|PerPage){
        let savings=if s.b{458}else{230};
        let pages=if s.b{581}else{294};
        assert_eq!(s.pages,pages*samples);
        assert_eq!(s.calls,(pages-if s.batch{savings}else{0})*samples);
        assert_eq!(s.runs,if !s.batch{0}else if s.b{66*samples}else{33*samples});
        if matches!(fault,PerCall|PerPage){
            if s.batch && fault==PerCall {
                let per=if s.b{20}else{10};
                assert_eq!(s.sent_at-s.begin,5+2*per);
                assert_eq!(s.received_at-s.sent_at,per);
            }else{assert_eq!(s.now-s.begin,if s.b{100}else{103});}
        }else{
            assert_eq!(s.sent_at-s.begin,if fault==Margin{99}else{71});
            assert_eq!(s.received_at-s.sent_at,20);
        }
    }
    bump(|s|s.supervisor=true);
    fixture::cleanup();
    for id in [1,2]{assert_eq!(native_ipc::os_ipc_retire_v1(id),0);}
    println!("host layout={} mode={} case={} rc={} samples={} read_copies={} send_attempts={} enqueued={} delivered={} calls={} pages={} elapsed={:?} trace={:?}",
        args[1],args[2],args[3],exit,s.samples,s.copy_read,s.sends,s.sent_at!=0,s.ready,s.calls,s.pages,(s.reads>0).then(||if s.sent_at!=0{s.sent_at-s.begin}else{s.now-s.begin}),data);
}
