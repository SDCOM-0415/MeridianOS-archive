#!/usr/bin/env python3
"""Host-only failure-log regression. Run from the candidate main repo.
No provider, service, authority, real task, key or boot context is built.
The extracted production code uses a shape-only Book with Option<()> flags.
"""
import hashlib
import re
import subprocess as sp
import tempfile
from pathlib import Path
def run(*cmd):
    print('+', *cmd, flush=True)
    sp.run(cmd,check=True)
BASE='66d1765ae56614a87f866e976d28b3bd8a1075c5'
def previous(f):
    return sp.check_output(['git','show',BASE+':'+f],text=True)
src='src/kernel/installed_supervisor.rs'
auth='src/kernel/installed_authority.rs'
boot='src/boot/installed/main.c'
old=previous(src)
new=Path(src).read_text()
issuer=Path(auth).read_text()
entry=Path(boot).read_text()
assert issuer==previous(auth) and entry==previous(boot)
assert entry.count('os_process_boot_revoke_v1();')==1
markers=['if (p.status != OS_PROCESS_OK)', 'os_process_boot_supervise_v1();',
         'protected console unavailable','credential provider unavailable',
         'os_process_boot_revoke_v1();','init not published; status=']
assert [entry.index(m) for m in markers]==sorted(entry.index(m) for m in markers)
supplied=issuer[issuer.index('    fn retire(&mut self) {'):issuer.index('// Only the preflight of a fully registered issuer')]
ids='\n'.join(re.findall(r'const (?:NO_CONSOLE|NO_CREDENTIALS|REVOKED): u32 = \d+;', issuer))
assert len(ids.splitlines())==3
f='#[no_mangle]\npub extern "C" fn os_process_boot_revoke_v1()'
before=old[old.index(f):].replace(f,'fn previous_revoke()')
after=new[new.index('fn failed_tables('):]
assert old[:old.index(f)]==new[:new.index('// The first failed hold')]
for key,part in [('unchanged entry',entry), ('access/console/retire',supplied),('new failure path',after)]:
    print(key,hashlib.sha256(part.encode()).hexdigest(),flush=True)
rs=ids+r'''
use core::{cell::UnsafeCell,sync::atomic::{AtomicBool, AtomicU32, Ordering}};
static MODE: AtomicU32=AtomicU32::new(0);
static HELD: AtomicBool=AtomicBool::new(false);
static EVENT: AtomicU32=AtomicU32::new(0);
static DROPS: AtomicU32=AtomicU32::new(0);
fn mode()->u32{MODE.load(Ordering::SeqCst)}
struct Guard{supervisor:bool}
impl Guard{
    fn enter()->Option<Self>{
        if mode()==1{return None;}
        assert!(!HELD.swap(true,Ordering::SeqCst));
        Some(Self{supervisor:mode()!=2})
    }
}
impl Drop for Guard{
    fn drop(&mut self){
        assert!(HELD.swap(false,Ordering::SeqCst));
        assert_eq!(BUSY.load(Ordering::SeqCst),mode()==4);
        assert_eq!(EVENT.swap(2,Ordering::SeqCst),u32::from(mode()==0));
        DROPS.fetch_add(1,Ordering::SeqCst);
    }
}
unsafe fn os_thread_can_park_v1()->bool{mode()!=3}
#[derive(Clone,Copy,Debug,PartialEq)]
struct Output(u32);
impl Output{
    fn clear(&mut self){
        assert!(HELD.load(Ordering::SeqCst)&&BUSY.load(Ordering::SeqCst));
        assert_eq!(EVENT.swap(1,Ordering::SeqCst),0);
        self.0+=1;
    }
}
#[derive(Clone,Copy,Debug,PartialEq)]
struct Book{
    frozen:bool,installed:bool,attempted:bool,status:u32,
    terminal:Option<()>,credentials:Option<()>,
    group:Option<()>,jobs:[Option<()>;3],output:Output,
}
impl Book {
    const EMPTY:Self=Self{frozen:false,installed:false,attempted:false,status:0,
        terminal:None,credentials:None,group:None,jobs:[None;3],output:Output(0)};
''' + supplied + before + after + r'''
#[no_mangle]
pub extern "C" fn assert_after_drop(){
    assert!(!HELD.load(Ordering::SeqCst) && !BUSY.load(Ordering::SeqCst));
    assert_eq!(EVENT.swap(3,Ordering::SeqCst),2);
    assert_eq!(DROPS.load(Ordering::SeqCst),1);
    let current=unsafe{*RESIDENT.0.get()};
    assert!(current.frozen&&current.attempted&&current.status==REVOKED);
    assert!(current.group.is_none()&&current.jobs.iter().all(Option::is_none));
    assert_eq!(current.output.0,1);
}
fn reset(b:Book,m:u32){
    assert!(!HELD.load(Ordering::SeqCst));
    MODE.store(m,Ordering::SeqCst);
    BUSY.store(m==4,Ordering::SeqCst);
    EVENT.store(0,Ordering::SeqCst);
    DROPS.store(0,Ordering::SeqCst);
    unsafe{*RESIDENT.0.get()=b;}
}
fn check(b:Book,m:u32,want_event:u32){
    assert_eq!(unsafe{*RESIDENT.0.get()},b);
    assert_eq!(DROPS.load(Ordering::SeqCst),u32::from(m!=1));
    assert_eq!(EVENT.load(Ordering::SeqCst),want_event);
    assert_eq!(BUSY.load(Ordering::SeqCst),m==4);
    assert!(!HELD.load(Ordering::SeqCst));
}
#[no_mangle]
pub extern "C" fn evaluate(flags:u32,status:u32,m:u32,emits:bool){
    let b=|n:u32|flags&(1<<n)!=0;
    let v=|n|b(n).then_some(());
    let orig=Book{terminal:v(0),credentials:v(1),frozen:b(2),installed:b(3),
        attempted:b(4),group:v(5),jobs:[v(6),v(7),v(8)],status,output:Output(0)};
    let mut expect=orig;
    if m==0{
        expect.frozen=true; expect.attempted=true;expect.status=REVOKED;
        expect.group=None;expect.jobs=[None;3];expect.output=Output(1);
    }
    let event=if m==1 {0} else {2};
    reset(orig,m);previous_revoke();check(expect,m,event);
    reset(orig,m);os_process_boot_revoke_v1();check(expect,m,if emits {3}else{event});
    // A repeat still retires but cannot log the old status twice.
    if m==0{
        expect.output=Output(2);EVENT.store(0,Ordering::SeqCst);DROPS.store(0,Ordering::SeqCst);
        os_process_boot_revoke_v1();check(expect,m,2);
    }
}
'''
c=r'''
#include <stdbool.h>
#include <stdint.h>
#include <assert.h>
#include <string.h>
#include <stdio.h>
#include "src/kernel/installed_authority.h"
extern void evaluate(uint32_t,uint32_t,uint32_t,bool);
extern void assert_after_drop(void);
static unsigned calls;
static const char *expected;
void os_log(const char *message){
    assert_after_drop();assert(expected && !calls && !strcmp(message,expected));++calls;
}
int main(void){
    const uint32_t statuses[]={OS_BOOT_ABSENT,OS_BOOT_NO_CONSOLE,OS_BOOT_NO_CREDENTIALS,OS_BOOT_STARTING,
        OS_BOOT_READY,OS_BOOT_STOPPING,OS_BOOT_REVOKED,7u,0x80000001u,0xffffffffu};
    const char *labels[]={"INSTALLED: registered provider tables: none\n",
        "INSTALLED: registered provider tables: terminal\n",
        "INSTALLED: registered provider tables: credentials\n",
        "INSTALLED: registered provider tables: terminal credentials\n"};
    unsigned same=0,guard_failed=0,silent=0,counts[4]={0},repeats=0;
    for (unsigned i=0;i<sizeof statuses/sizeof *statuses;i++){
        uint32_t s=statuses[i];
        for (unsigned flags=0;flags<512;flags++) for (unsigned mode=0;mode<5;mode++){
            bool report=mode==0&&(flags>>2)==7u&&
                (s==OS_BOOT_NO_CONSOLE||(s==OS_BOOT_NO_CREDENTIALS&&(flags&1)));
            calls=0;expected=report?labels[flags&3]:NULL;
            evaluate(flags,s,mode,report);
            assert(calls==(unsigned)report);
            if(report)counts[flags&3]++;else silent++;
            same++;if(mode)guard_failed++;else repeats++;
        }
    }
    assert(same==25600 && guard_failed==20480 && silent==25594 && repeats==5120);
    assert(counts[0]==1&&counts[1]==2&&counts[2]==1&&counts[3]==2);
    printf("PASS old/new=%u guard_denied=%u retired=%u repeat_no_log=%u quiet=%u static_labels=%u/%u/%u/%u post_drop=yes\n",
        same,guard_failed,same-guard_failed,repeats,silent,counts[0],counts[1],counts[2],counts[3]);
    return 0;
}
'''
with tempfile.TemporaryDirectory(prefix='provider-tables-') as td:
    d=Path(td)
    (d/'matrix.rs').write_text(rs)
    (d/'matrix.c').write_text(c)
    for opt,cc,extra in [('2','gcc',['-O2','-fsanitize=undefined','-fno-sanitize-recover=all']),('z','clang',['-Oz'])]:
        run('rustc','--edition=2021','--crate-type=staticlib','-Dwarnings','-Cpanic=abort','-Copt-level='+opt,str(d/'matrix.rs'),'-o',str(d/'pure.a'))
        run(cc,'-std=c17','-Wall','-Wextra','-Werror','-I.','-Iinclude',*extra,str(d/'matrix.c'),str(d/'pure.a'),'-lm','-ldl','-lpthread','-o',str(d/'matrix'))
        run(str(d/'matrix'))
