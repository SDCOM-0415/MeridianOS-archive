"""Host-only control cases on x86-64 Linux. Run at the pinned source root.

No Meridian system call, scheduler, clock or hardware interrupt is emulated
as independent guest evidence. Only the FP instructions execute natively.
"""
from hashlib import sha256
from pathlib import Path
import platform
import subprocess as sp
import sys
from tempfile import TemporaryDirectory

if not __debug__ or sys.platform != "linux" or platform.machine() != "x86_64":
    raise SystemExit("Run with python3, no -O, on x86-64 Linux")


def checked(path, digest):
    data = Path(path).read_bytes()
    if sha256(data).hexdigest() != digest:
        raise SystemExit("Unexpected source revision: " + path)
    return data.decode("utf-8")


source = checked("src/user/x86_64/clock.asm",
                 "121de55edbbba6555379dda38115ed87b5e0bb6fa497e2f87babaf70e7caca85")
src = checked("src/kernel/process_native.rs",
              "80ff294e6e06fc4ffda74e343043c46be1db87b0891b85ea32e31ffedc42809c")
wire = checked("sdk/rust/native_v1.rs",
               "e07b393fa9f218a18990a1947923fa4802a83e697b4199f05ac8fc6a27ab4c28")
main = source[source.index("%macro query"):].replace("    syscall", "    call answer")
assert main.count("    call answer") == 2
workspace = TemporaryDirectory(prefix="meridian-fx-")
out = Path(workspace.name)
(out / "native_v1.rs").write_text(wire)

# The host wrapper supplies only INFO, PID and three nominal tick samples.
# Normal processes continue to use the real entry in the original ELF.
head='''bits 64
default rel
%define V1 0x4d52000100000000
%define CLOCK_FX 1
section .rodata align=16
clean: dd 0x37f
    times 5 dd 0
    dd 0x1f80
    times 512-28 db 0
record: dq 0,0,PID
section .bss align=16
saved: resb 512
now: resq 1
section .text
global _start
_start:
    fxrstor64 [clean]
    BOOT_ACTION
    lea rdi,[record]
    jmp entry
answer:
    ; Only the hardware state is real. All requests are synthetic here.
    cmp eax, 3
    jne .continue
    mov eax,60
    syscall
    ud2
.continue:
    fxsave64 [saved]
    fxrstor64 [clean]
    fxrstor64 [saved]
    cmp eax,0
    jne .pid
    mov edx,15
    jmp .resume
.pid:
    cmp eax,1
    jne .ticks
    mov rdx,[record+16]
    jmp .resume
.ticks:
    add qword [now],4
    mov rdx,[now]
    cmp rdx,12
    jne .resume
    LATE_ACTION
.resume:
    xor eax,eax
    ret
'''
cases=[
 ('ok','','',8),
 ('entry-xmm','pcmpeqd xmm15, xmm15','',1),
 ('entry-x87','fld1','',1),
 ('entry-mxcsr','ldmxcsr [round]','',1),
 ('entry-fcw','fldcw [round87]','',1),
 ('setup-xmm','','',2),
 ('setup-x87','','',2),
 ('resume-xmm0','','pxor xmm0, xmm0',3),
 ('resume-xmm15','','pxor xmm15, xmm15',3),
 ('resume-xmm-high','','pshufd xmm7, xmm7,0x44',3),
 ('resume-mxcsr','','ldmxcsr [clean+24]',3),
 ('resume-fcw','','fldcw [clean]',3),
 ('resume-x87-rotated','','fincstp',3),
 ('resume-x87-value','','fchs',3),
 ('resume-x87-tag','','ffree st3',3),
 ('resume-fail-clock','','mov eax,1\n    ret',0),
]
for pid in (1,2,0xffffffff,0xf000000000000001):
    for name,before,late,expected in cases:
        data=head.replace('BOOT_ACTION',before).replace('LATE_ACTION',late)+main+'\nsection .rodata\nround: dd 0x3f80\nround87: dw 0x77f\n'
        if name=='setup-xmm': data=data.replace('    mov ebp, 2','    pxor xmm2,xmm2\n    mov ebp, 2')
        if name=='setup-x87': data=data.replace('    mov ebp, 2','    fchs\n    mov ebp, 2')
        asm=out/'sample.asm';o=out/'sample.o';b=out/'sample'
        asm.write_text(data)
        sp.run(['nasm','-f','elf64','-Wall','-w-reloc-rel-dword','-Werror',f'-DPID={pid}',str(asm),'-o',str(o)],check=True)
        sp.run(['ld','-static','-z','noexecstack',str(o),'-o',str(b)],check=True)
        status=sp.run([str(b)],timeout=3).returncode
        assert status == expected, (pid, name, expected, status)
print('PASS scenarios', len(cases)*4, flush=True)

# The real observation code with a synthetic two-slot store.
start=src.index('#[cfg(os_native_clock_fx)]\n#[repr(C)]')
end=src.index('#[cfg(os_native_gate)]\npub(super) mod builtin',start)
dst = out / 'fx_observer.rs'
dst.write_text('''
#![allow(dead_code)]
const SUPERVISOR:u64=0;
const NO_RETURN:u32=2;
const NATIVE_EXITED:u32=0x101;
fn invariant()->! { panic!("unexpected invariant") }
use std::cell::RefCell;
#[derive(Clone,Copy)]
struct Usage { calls:u64, preempted:u64 }
#[derive(Clone,Copy)]
struct Record {pid:u64, parent:u64, clock:bool, task:u64, reason:u32, value:u32,
    usage:Usage, fx_window:profile::FxWindow }
#[derive(Clone,Copy)]
struct Store {slots:[Record;2]}
struct Guard { supervisor:bool,current:usize,store:Store }
thread_local!{static SUP: RefCell<Option<(bool,Store)>>=const{RefCell::new(None)};}
impl Guard {
    fn store(&mut self)->&mut Store { &mut self.store }
    fn bound(&mut self)->Option<&mut Record> { self.store.slots.get_mut(self.current) }
    fn enter()->Option<Self> {
        SUP.with(|s|s.borrow().map(|(supervisor,store)| Self {supervisor,current:0,store}))
    }
}
#[path="native_v1.rs"] mod wire;
mod profile {
use super::*;
''' +src[start:end]+'''
fn make()->Guard{
    let r= Record{pid:1,parent:0,clock:true,task:1,reason:NO_RETURN,value:0,
        usage:Usage{calls:0,preempted:0}, fx_window:FxWindow::EMPTY};
    Guard{supervisor:false,current:0,store: Store{slots:[r,Record{pid:2,task:2,..r}]}}
}
fn actual(g:&mut Guard, i:usize,op:u32,preempted:u64){
    g.current=i;
    g.store.slots[i].usage.calls+=1;
    g.store.slots[i].usage.preempted=preempted;
    FxWindow::observe(g,wire::TAG|u64::from(op));
}
fn read(g:&Guard, supervisor:bool, pid:u64)->(u64,u64){
    SUP.with(|s|*s.borrow_mut()=Some((supervisor,g.store)));
    let t=os_process_native_clock_fx_v1(pid);
    (t.switches,t.peer)
}
fn exit(g:&mut Guard, i:usize,n:u32){
    let r=&mut g.store.slots[i]; r.task=0;r.reason=NATIVE_EXITED;r.value=n;
}
pub(super) fn test(){
    use wire::{INFO,PID,TICKS,EXIT};
    // Enumerate every interleaving of two INFO/PID/TICKS/TICKS/EXIT streams.
    // Code under test may only expose an intervening query, and only
    // confirmed switches after the first INFO through the final TICKS.
    let ops=[INFO,PID,TICKS,TICKS,EXIT];
    let mut counts=[0usize;3];
    let mut checked=0;
    for bits in 0u32..1024 {
        if bits.count_ones()!=5 {continue;}
        for first in [0,2] { for extra in [0,3] {
            let mut g=make();
            let mut at=[0usize;2];
            let mut events=[[(0usize,0u64);5];2];
            for pos in 0..10 {
                let i=((bits>>pos)&1) as usize;
                let k=at[i];
                let switches=if k==0{first}else{first+extra+k as u64-1};
                events[i][k]=(pos,switches);
                actual(&mut g,i,ops[k],switches);
                if k<4 {assert_eq!(read(&g,true,(i+1) as u64),(0,0));}
                else {exit(&mut g,i,8);}
                at[i]+=1;
            }
            let mut mutual=0;
            for i in 0..2 {
                let start=events[i][0];
                let end=events[i][3];
                let pid=(i+1) as u64;
                let peer=if events[1-i][..4].iter().any(|e|start.0<e.0&&e.0<end.0) {
                    mutual+=1;(2-i) as u64
                } else {0};
                assert_eq!(read(&g,true,pid),(end.1-start.1,peer));
                assert_eq!(read(&g,false,pid),(0,0));
                checked+=1;
            }
            counts[mutual]+=1;
        }}
    }
    assert_eq!(checked,2016);
    println!("PASS streams={} task-results={checked} zero/one/both-peer={counts:?}",checked/2);
    let mut g=make();
    for (i,op,n) in [(0,INFO,4),(1,INFO,4),(0,PID,4),(1,PID,4),(0,TICKS,4),(1,TICKS,4),(0,EXIT,7),(1,EXIT,7)] {
        actual(&mut g,i,op,n);
    }
    exit(&mut g,0,8);
    assert_eq!(read(&g,true,1),(0,2));
    assert_eq!(read(&g,true,0),(0,0)); assert_eq!(read(&g,true,3),(0,0));
    for value in 0..8 {
        exit(&mut g,1,value);
        assert_eq!(read(&g,true,2),(0,0));
    }
    exit(&mut g,1,8);
    assert_eq!(read(&g,true,2),(0,1));
    g.store.slots[1].reason=0x103;
    assert_eq!(read(&g,true,2),(0,0));
    for kind in 0..3 {
        let mut g=make();
        match kind {
            0=>g.store.slots[1].clock=false, 1=>g.store.slots[1].parent=7,_=>(),
        }
        actual(&mut g,0,INFO,1);
        actual(&mut g,1,if kind==2 {PID} else {INFO},2);
        actual(&mut g,0,TICKS,5);
        exit(&mut g,0,8);
        assert_eq!(read(&g,true,1),(4,0));
    }
    println!("PASS before/after-window and failed/foreign/incomplete branches");
}
}
fn main(){profile::test();}
''')

exe = out / "fx_observer"
sp.run(["rustc", "--edition=2021", "--cfg", "os_native_clock_fx", "-D", "warnings",
        str(dst), "-o", str(exe)], check=True)
sp.run([str(exe)], check=True, timeout=10)
workspace.cleanup()
