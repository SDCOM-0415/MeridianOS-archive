#!/usr/bin/env python3
"""Host-only Linux regression: distinguish all four service readiness edges.
No boot, issuer/owner registration, login data, device, guest or login claim.
Usage: python3 role5_fifo.py /path/to/MeridianOS
"""
import json
from pathlib import Path
import subprocess as sp
import sys
from tempfile import TemporaryDirectory

if sys.platform != 'linux' or len(sys.argv) != 2:
    raise SystemExit(__doc__)
root = Path(sys.argv[1]).resolve(strict=True)
src = root/'src/kernel'

def part(name, start, end):
    data = (src/f'installed_{name}.rs').read_text()
    assert data.count(start) == 1, (name, start)
    a = data.index(start)
    return data[a:data.index(end, a)] if end else data[a:]

def file(name):
    return json.dumps(str((src/name).resolve(strict=True)))

# Bind unchanged kernel code to a deliberately local, short-lived *model* of
# the two ledgers. Do not install even a test terminal, credential source,
# storage broker or privileged caller. No protected artifacts are loaded.
rust = r'''
#![allow(dead_code)]
#[cfg(not(target_os="linux"))] compile_error!("host-only");
extern crate fifo;
use std::{ptr,ffi::c_void,sync::{Mutex,MutexGuard,atomic::{AtomicBool,AtomicU32,Ordering::Relaxed}}};
#[path=@wire] mod wire;
#[path=@values] mod values;
#[path=@ipc] mod ipc;
#[path=@supervisor] mod supervisor;
use values::{Epoch, Identity, Owner, Digest, Request, Answer};
use wire::{CLOSED,DENIED,LIMIT,IO,OK};
use supervisor::{Control,Output};
fn invariant()->! {panic!("unexpected kernel invariant")}
fn failed()->! {invariant()}
fn err(status:u32)->wire::Reply {wire::Reply{status:status as u64,value:0}}
fn ok(value:u64)->wire::Reply {wire::Reply{status:0,value}}
static DEPTH:AtomicU32=AtomicU32::new(0);
#[no_mangle] extern "C" fn os_preempt_disable_v1()->bool{DEPTH.fetch_add(1,Relaxed); true}
#[no_mangle] extern "C" fn os_preempt_enable_v1()->bool{DEPTH.fetch_sub(1,Relaxed)>0}
#[no_mangle] extern "C" fn os_panic(_: *const i8)->!{invariant()}
#[no_mangle] extern "C" fn os_log(_: *const i8){invariant()}
#[repr(C)] struct Principal {token:u64,status:u32,reserved:u32}
extern "C" {
    fn os_ipc_register_v1()->Principal;
    fn os_ipc_retire_v1(p:u64)->u32;
    fn os_ipc_installed_live_v1(p:u64)->bool;
}
fn principal()->u64 {let p=unsafe{os_ipc_register_v1()}; assert_eq!(p.status,0); p.token}
fn retire(p:u64){assert_eq!(unsafe{os_ipc_retire_v1(p)},0);}
unsafe fn os_scheduler_installed_console_v1()->bool {CONSOLE.load(Relaxed)}
unsafe fn os_ticks()->u64 {50}
const E:Epoch=Epoch{view:80,inventory:81};
static MOUNTED:AtomicBool=AtomicBool::new(true);
unsafe fn os_installed_storage_committed_v1(e:Epoch)->bool {e==E && MOUNTED.load(Relaxed)}
struct Mounts {root:u64,home:u64}
unsafe fn os_installed_storage_mounts_v1(e:Epoch)->Mounts {
    if os_installed_storage_committed_v1(e){Mounts{root:82,home:83}}else{Mounts{root:0,home:0}}
}
#[derive(Clone,Copy,PartialEq)]
struct Objects {input:u64,output:u64,error:u64}
#[derive(Clone,Copy,PartialEq)]
struct Grant {init:Identity,worker:Identity,objects:Objects,role:u32,local:Objects}
#[derive(Clone,Copy)] struct Task {id:Identity,role:u32}
impl Task{
    fn held(&self)->bool {unsafe{os_ipc_installed_live_v1(self.id.owner.principal)}}
    fn executing(&self)->bool {self.held() && self.role==4}
}
struct Slots {objects:[u64;3],local:[u64;5]}
#[derive(Clone,Copy)] struct Scope {
    init:Identity,logind:Digest,input:u64,output:u64,error:u64,terminal:u64,root:u64,home:u64
}
struct Security {scope:Scope,bound:Option<Identity>}
impl Security {
    fn current(&self)->bool {unsafe{os_installed_storage_committed_v1(self.scope.init.epoch)}}
}
mod cover {use super::*; impl Security { @covers }}
struct Group {init:Task,slots:Slots,security:Security,control:Control}
#[derive(Clone,Copy)] struct Job {task:Task,grant:Grant,committed:bool}
struct Book {
    group:Option<Group>,jobs:[Option<Job>;3],status:u32,installed:bool,output:Output,
    attempted:bool,frozen:bool,terminal:Option<()>,credentials:Option<()>,
}
@phases
impl Book {
    @book
    @retire
}
static BOOK:Mutex<Option<Book>>=Mutex::new(None);
fn access<T>(fallback:T, f:impl FnOnce(&mut Book)->T)->T {
    BOOK.try_lock().unwrap().as_mut().map_or(fallback,f)
}
fn console<T>(fallback:T,f:impl FnOnce(&mut Book)->T)->T{
    if !CONSOLE.load(Relaxed){fallback}else{access(fallback,f)}
}
struct State {login:Option<ipc::Pipes>,bound:[bool;2]}

#[derive(Clone,Copy)] struct Member {ready:u32,identity:Identity}
struct Workers {supervised:bool,io:State,grant:Grant}
struct First {workers:Workers,member:Option<Member>}
struct Store {first:First}
static LEDGER:Mutex<Option<Store>>=Mutex::new(None);
static CONSOLE:AtomicBool=AtomicBool::new(true);
struct Guard {supervisor:bool,storage:MutexGuard<'static,Option<Store>>}
impl Guard{
    fn enter()->Option<Self>{Some(Self{supervisor:CONSOLE.load(Relaxed),storage:LEDGER.try_lock().ok()?})}
    fn store(&mut self)->&mut Store {self.storage.as_mut().unwrap()}
}
fn ledger<T>(f:impl FnOnce(&mut Store)->T)->T{f(Guard::enter().unwrap().store())}
fn live(s:&mut Store,n:usize)->Option<Grant>{
    let g=s.first.workers.grant;
    if n!=2 || s.first.member?.identity!=g.init || s.first.member?.ready&3!=3{return None}
    access(None,|b|b.job(n).filter(|j|j.grant==g).map(|j|j.grant))
}
type Space=u64;
fn sealed(_:usize,space:u64)->Space{space}
fn mapped(_: &Store,g:Grant)->Option<Space>{Some(g.worker.owner.space)}
fn role(n:usize)->u32{assert_eq!(n,2);5}
unsafe fn os_scheduler_installed_parked_v1(task:u64,space:Space,queue:*const c_void)->bool {
    task==space+10 && ((task==11 && queue==exchange::queue_id(0))||(task==14 && queue==exchange::queue_id(3)))
}
unsafe fn os_user_space_installed_output_v1(space:Space,task:u64,kind:u32,queue:*const c_void,
                           address:u64,capacity:u32,n:u32,data:*const u8)->bool {
    os_scheduler_installed_parked_v1(task,space,queue) && kind==4 && address==101 && capacity==64 &&
      ((n==0 && data.is_null()) || (n==8 && !data.is_null() && std::slice::from_raw_parts(data,8)==b"ready-v1"))
}
const BIND:u32=0;
#[derive(Clone,Copy)] struct Actor{owner:Owner}
#[derive(Clone,Copy)] struct Offer{current:Actor,op:u32,data:[u8;8],generation:u64}
mod exchange{
    use super::*;
    struct Answer { status:u32, bytes:u32, data:[u8;184] }
    @exchange
    impl State { @signals }
    @control
    pub(super) fn queue_id(i:usize)->*const c_void{ wait_key(i) }
    pub(super) fn send(g:Grant,send:bool,deadline:u64)->u32 {
        let x=Exchange{caller:if send{3}else{0},n:2,address:101,capacity:if send{8}else{64},
            deadline,reply:None,sleeping:false,offer:Offer{
                current:Actor{owner:if send{g.worker.owner}else{g.init.owner}},
                op:if send{wire::SEND}else{wire::RECV},data:if send{*b"ready-v1"}else{[0;8]},
                generation:g.worker.generation}};
        let r=ledger(|s|control(s,x));
        assert_eq!(r.value,if r.status==0{8}else{0});
        r.status as u32
    }
}

mod process_init {
    pub(super) mod children {
        use super::super::*;
        @children
        pub(in crate) fn notify(s:&mut Store){supervisor(s,true)}
    }
}
use process_init::children::ready_login;
mod gates {
    use super::*;
    @committed
    @loginlive
}
use gates::{committed_login,os_process_boot_login_live_v1 as probe};
use supervisor::{os_process_boot_supervise_v1 as supervise,os_process_boot_stop_v1 as stop};
fn id(idx:u64)->Identity{
    Identity{epoch:E,generation:90+idx,owner:Owner{pid:idx,task:10+idx,space:idx,principal:principal()},
        uid:995+idx as u32,gid:995+idx as u32,digest:Digest([idx as u8;32])}
}
fn fixture()->Grant{
    let init=id(1);
    let o=Objects{input:201,output:202,error:203};
    let jobs=[6,3,5].map(|role| {
        let w=id(match role {6=>2,3=>3,_=>4});
        Some(Job{task:Task{id:w,role},grant:Grant{init,worker:w,role,objects:o,local:o},committed:true})
    });
    let g=jobs[2].unwrap().grant;
    let scope=Scope{init,logind:g.worker.digest,input:o.input,output:o.output,error:o.error,terminal:211,root:82,home:83};
    let group=Group{init:Task{id:init,role:4},slots:Slots{local:[31,32,33,34,35],objects:[o.input,o.output,o.error]},
          security:Security{scope,bound:Some(g.worker)},control:Control::open(init.owner.principal).unwrap()};
    let b=Book{group:Some(group),jobs,status:STARTING,installed:true,output:Output::EMPTY,
               attempted:true,frozen:true,terminal:None,credentials:None};
    assert!(BOOK.lock().unwrap().replace(b).is_none());
    let io=State{login:Some(ipc::Pipes::new(init.owner.principal,g.worker.owner.principal).unwrap()),bound:[true;2]};
    let first=First{member:Some(Member{identity:init,ready:3}),workers:Workers{supervised:false,io,grant:g}};
    assert!(LEDGER.lock().unwrap().replace(Store{first}).is_none());
    g
}
fn post_init(g:Grant)->u32{
    let mut r=Request{identity:g.init,subject:34,deadline:0,op:wire::SEND,slot:3,bytes:8,reserved:0,data:[0;256]};
    r.data[..8].copy_from_slice(b"ready-v1");
    assert_eq!(ledger(|s|s.first.member.unwrap().ready),7);
    let a=unsafe{supervisor::perform(&r)};
    if a.status==0 {ledger(process_init::children::notify)}
    a.status as u32
}
fn main(){
    let mode=std::env::args().nth(1).unwrap();
    let g=fixture();
    let test=||probe(Some(&g.init),Some(&g.worker),211);
    let eligible=||ledger(|s|ready_login(s).is_some());
    let ready=||ledger(|s|s.first.member.unwrap().ready);
    let send=|g|exchange::send(g,true,0);
    let recv=|when|exchange::send(g,false,when);
    assert!(committed_login(&g));
    assert_eq!(supervise(),STARTING);
    assert!(!eligible() && !test() && !stop());
    let mut wrong=g;
    wrong.worker.generation+=1;
    assert!(!committed_login(&wrong));
    assert_eq!(send(wrong),DENIED);
    wrong=g; wrong.worker.owner.task+=1;
    assert_eq!(send(wrong),DENIED);
    assert_eq!(recv(51),wire::AGAIN);
    assert_eq!(send(g),OK);
    assert_eq!(send(g),DENIED);
    assert_eq!(ready(),3);
    assert!(!eligible() && !test());
    assert_eq!(recv(50),wire::TIMEOUT);
    assert_eq!(ready(),3);
    assert_eq!(recv(51),OK);
    assert_eq!(recv(51),CLOSED);
    assert_eq!(ready(),7);
    assert!(!eligible() && !test() && !stop());
    assert_eq!(supervise(),STARTING);
    assert_eq!(post_init(g),OK);
    assert_eq!(post_init(g),DENIED);
    assert!(eligible() && !test() && !stop());
    assert_eq!(access(0,|b|b.status),STARTING);
    match mode.as_str() {
        "queued-loss" => MOUNTED.store(false,Relaxed),
        "wrong-group" => ledger(|s|s.first.workers.grant.init.generation+=1),
        "worker-exit" => retire(g.worker.owner.principal),
        "wrong-stream" => access((),|b|b.group.as_mut().unwrap().slots.objects[1]+=1),
        "normal" | "post-loss" => (),
        _ => panic!("unknown mode"),
    }
    if mode=="normal" || mode=="post-loss" {
        assert_eq!(supervise(),READY);
        assert!(eligible() && test() && !committed_login(&g));
        assert_eq!(supervise(),READY);
        assert!(!probe(Some(&g.init),Some(&wrong.worker),211));
        assert!(!probe(Some(&g.init),Some(&g.worker),212));
        let mut other=g.init; other.epoch.inventory+=1;
        assert!(!probe(Some(&other),Some(&g.worker),211));
        CONSOLE.store(false,Relaxed);
        assert!(!test() && !stop());
        assert_eq!(supervise(),ABSENT);
        CONSOLE.store(true,Relaxed);
        if mode=="post-loss" {
            MOUNTED.store(false,Relaxed);
            assert!(!test());
            assert_eq!(supervise(),REVOKED);
        } else {
            assert!(stop());
            assert_eq!(supervise(),STOPPING);
        }
    } else {
        assert_eq!(supervise(),REVOKED);
    }
    assert!(!eligible() && !test() && !stop());
    assert_eq!(DEPTH.load(Relaxed),0);
    println!("PASS {}: role5 queued -> init received -> init queued (probe denied) -> {}",mode,
        if mode=="normal"{"supervisor received -> probe accepted -> STOP closed"}else{"revoked; probe denied"});
}
'''
parts = {
    'wire': file('../../sdk/rust/native_v1.rs'), 'values':file('init_values.rs'),
    'ipc':file('installed_storage_ipc.rs'), 'supervisor':file('installed_supervisor.rs'),
    'covers':part('providers','    pub(super) fn covers(', '\n    pub(super) fn detach('),
    'phases':part('authority','const ABSENT:', '// Deployment-only'),
    'book':part('authority','    fn current(&mut self) -> Option<&mut Group>', '    fn child('),
    'retire':part('authority','    fn retire(&mut self)', '\n}\n\nstruct Resident'),
    'signals':part('child_io','    fn login_signal(', '    pub(super) fn detach('),
    'exchange':part('child_io','#[derive(Clone, Copy)]\nstruct Exchange', 'pub(super) struct State'),
    'control':part('child_io','fn control(s:', 'fn wake('),
    'children':part('children','#[derive(Clone, Copy, PartialEq)]\npub(crate) struct Login', 'static LAUNCH:'),
    'committed':part('authority','pub(super) fn committed_login(', 'unsafe extern "C" fn commit_child('),
    'loginlive':part('providers','pub extern "C" fn os_process_boot_login_live_v1(', '// Terminal and credential owners'),
}
for tag,chunk in parts.items():
    assert rust.count('@'+tag) == 1, tag
    rust=rust.replace('@'+tag,chunk)
with TemporaryDirectory(prefix='role5-host-') as tmp:
    d=Path(tmp)
    (d/'main.rs').write_text(rust)
    for opt in ['0','2']:
        flags = ['rustc','--edition=2021','--cfg','os_installed_authority','--cfg','os_installed_init','-Copt-level='+opt,'-Dwarnings']
        print('Linux host rustc opt-level='+opt+'; synthetic ledger; no service/credential issuer or guest',flush=True)
        sp.run(flags+['--crate-type=rlib','--crate-name=fifo',src/'ipc.rs','-o',d/'libfifo.rlib'],check=True)
        sp.run(flags+[d/'main.rs','--extern','fifo='+str(d/'libfifo.rlib'),'-o',d/'check'],check=True)
        for case in ['normal','queued-loss','post-loss','wrong-group','wrong-stream','worker-exit']:
            sp.run([d/'check',case],check=True)

