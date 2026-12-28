// Host memory only. No page-table installation or execution of any image.
#![allow(dead_code)]
mod early_plan;
mod user_copy;
include!("types.rs");

use std::{alloc::{alloc_zeroed, dealloc, Layout}, cell::RefCell};
const FRAMES: usize = 3 + 3 + 9 + IMAGE_PAGES + STACK_PAGES;
const DATA: u64 = 512;
const TABLE: u64 = 1024;
fn kind(table: bool) -> u64 { if table { TABLE } else { DATA } }
struct Pool {
    base: u64,
    types: [u64; FRAMES],
    live: bool,
    deny: u64,
    events: Vec<u64>,
}
impl Pool {
    fn layout() -> Layout { Layout::from_size_align(4096 * FRAMES, 4096).unwrap() }
    fn new() -> Self {
        let base = unsafe { alloc_zeroed(Self::layout()) } as u64;
        assert!(base != 0 && base + 4096 * (FRAMES as u64) < (1u64 << 52));
        let mut p = Self { base, types: [0; FRAMES], live: true, deny: 0, events: Vec::new() };
        p.types[..3].fill(TABLE);
        // One inert supervisor branch on either side of the user's PML4 slot.
        unsafe {
            (base as *mut u64).write((base+4096) | 3);
            (base as *mut u64).add(511).write((base+8192) | 3 | 32);
        }
        p
    }
    fn index(&self, pa: u64) -> usize {
        assert!(pa >= self.base && pa % 4096 == 0);
        let k = ((pa - self.base) / 4096) as usize;
        assert!(k < FRAMES);
        k
    }
}
impl Drop for Pool {
    fn drop(&mut self) { unsafe { dealloc(self.base as *mut u8, Self::layout()) } }
}
thread_local!(static HOST: RefCell<Pool> = RefCell::new(Pool::new()));
#[cfg(trace)]
fn record(frame: u64, index: usize) {
    HOST.with_borrow_mut(|p| {
        assert!(index < 512 && p.types[p.index(frame)] == TABLE);
        p.events.push(frame | index as u64);
    });
}
#[no_mangle]
#[inline(never)]
extern "C" fn os_arch_user_kernel_root_v1() -> u64 {
    HOST.with_borrow_mut(|p| {
        #[cfg(trace)] p.events.push(0);
        if p.live {p.base} else {0}
    })
}
unsafe extern "C" fn os_user_frame_alloc_v1(table: bool) -> u64 {
    HOST.with_borrow_mut(|p| {
        let k = p.types.iter().position(|&t| t==0).unwrap();
        p.types[k] = kind(table);
        let pa = p.base + k as u64 * 4096;
        (pa as *mut u8).write_bytes(0,4096);
        pa
    })
}
#[inline(never)]
unsafe extern "C" fn os_user_frame_owned_v1(pa: u64, table: bool) -> bool {
    HOST.with_borrow_mut(|p| {
        let k = p.index(pa);
        #[cfg(trace)] p.events.push(pa | kind(table));
        k >= 3 && pa != p.deny && p.types[k] == kind(table)
    })
}
unsafe extern "C" fn os_user_frame_free_v1(pa: u64, table: bool) -> bool {
    HOST.with_borrow_mut(|p| {
        let k = p.index(pa);
        assert!(k >= 3 && p.types[k] == kind(table));
        p.types[k] = 0;
        true
    })
}
unsafe extern "C" fn os_panic(_: *const core::ffi::c_char) -> ! { std::process::abort() }
extern "C" { fn os_early_elf_plan_v1(data: *const u8, bytes: usize) -> early_plan::Plan; }
fn main() { unsafe { arch::exercise() } }

mod arch {
    include!("tables.rs");
    use super::{HOST, TABLE, DATA, early_plan::{Load, MAX_LOADS}};
    use std::hint::black_box;
    #[derive(Default)]
    struct Stats {
        compared: usize, good: usize, layouts: usize, reads: usize, owners: usize,
        stale: usize, flags: usize, slots: usize, ownership: usize,
    }

    // Independent order oracle. Frame offsets reserve 512/1024 for ownership,
    // zero is the root query. No host addresses leave the process.
    fn order(m: &Map) -> (Vec<u64>, usize) {
        let kernel = HOST.with_borrow(|p| p.base);
        let mut e = vec![0];
        for pa in [m.root, m.pdpt, m.directory].into_iter().chain(m.tables) {
            if pa != 0 { e.push(pa | TABLE); }
        }
        for p in &m.leaves {
            let pa = p.entry & ADDRESS;
            if pa != 0 { e.push(pa | DATA); }
        }
        let pre = e.len();
        for j in 0..COUNT as u64 {
            for pa in [kernel, m.root, m.pdpt, m.directory] { e.push(pa|j); }
        }
        for pa in m.tables {
            if pa != 0 { e.extend((0..COUNT as u64).map(|j|pa|j)); }
        }
        (e, pre)
    }

    impl Stats {
        unsafe fn pair(&mut self, m: &Map, ok: bool, expected: &[u64]) {
            self.compared += 1;
            for (name, run) in [("before",Map::before as unsafe fn(&Map)->bool), ("after",Map::intact)] {
                #[cfg(trace)] HOST.with_borrow_mut(|p| p.events.clear());
                let result = run(m);
                assert_eq!(result,ok,"result: {name}, case {}",self.compared);
                #[cfg(trace)] HOST.with_borrow(|p| {
                    assert!(p.events==expected,"order: {name}, case {}, observed={} expected={}",
                            self.compared,p.events.len(),expected.len());
                });
            }
            let pre = expected.iter().skip(1).take_while(|&&x| x & (TABLE|DATA) != 0).count();
            self.good += ok as usize;
            self.reads += expected.len()-1-pre;
            self.owners += pre;
        }

        unsafe fn check(&mut self, m: &mut Map, deep: bool) {
            self.layouts += 1;
            let (e, head) = order(m);
            let n = m.leaves.iter().filter(|p| p.entry != 0).count();
            assert!(n >= 5 && n <= IMAGE_PAGES+STACK_PAGES);
            self.pair(m,true,&e);
            if !deep { return; }
            HOST.with_borrow_mut(|p| p.live=false);
            self.pair(m,false,&e[..1]);
            HOST.with_borrow_mut(|p| p.live=true);
            for k in 1..head {
                HOST.with_borrow_mut(|p| p.deny=e[k] & ADDRESS);
                self.pair(m,false,&e[..=k]);
                self.ownership += 1;
            }
            HOST.with_borrow_mut(|p| p.deny=0);
            self.pair(m,true,&e);

            // Each visited slot is independently checked as the first mismatch.
            // Hardware A is allowed on present entries, D only on writable leaves.
            for k in head..e.len() {
                let (frame, slot) = (e[k]&ADDRESS, (e[k] & 511) as usize);
                let was = read(frame,slot);
                let leaf = k>=head+COUNT*4;
                let bad = if leaf { if was==0 { ACCESSED } else { PRESENT } } else { DIRTY };
                write(frame,slot,was ^ bad);
                self.pair(m,false,&e[..=k]);
                self.slots += 1;
                if was != 0 {
                    write(frame,slot,was ^ ACCESSED);
                    self.pair(m,true,&e);
                    self.flags += 1;
                    if leaf {
                        for flag in [DIRTY, ACCESSED|DIRTY, WRITE, USER, NX] {
                            write(frame,slot,was ^ flag);
                            let ok = flag & DIRTY != 0 && was & WRITE != 0;
                            self.pair(m,ok,if ok {&e} else {&e[..=k]});
                            self.flags += 1;
                        }
                    }
                }
                write(frame,slot,was);
            }
            self.pair(m,true,&e);
            let pristine = m.leaves;
            for i in 0..n {
                let va = pristine[i].va;
                let slot = ((va-BASE)/PAGE) as usize;
                let target = m.tables[slot/COUNT] | (slot%COUNT) as u64;
                let end = e.iter().position(|&v|v==target).unwrap();
                for wrong in [0,BASE-PAGE,va-1,va+1,BASE+TABLES as u64*COUNT as u64*PAGE,
                              u64::MAX,pristine[(i+1)%n].va,pristine[(i+n-1)%n].va] {
                    m.leaves[i].va = wrong;
                    self.pair(m,false,&e[..=end]);
                    self.stale += 1;
                }
                m.leaves = pristine;
                if i+1 < n {
                    m.leaves.swap(i,i+1);
                    let (swapped, _) = order(m);
                    self.pair(m,false,&swapped[..=end]);
                    self.stale += 1;
                    m.leaves = pristine;
                }
            }
            if n < m.leaves.len() {
                // A zero journal entry is ignored, not a sentinel. A leftover
                // nonzero one is never accepted, even after the very last read.
                for gap in [0, n/2, n-1] {
                    m.leaves.copy_within(gap..n,gap+1);
                    m.leaves[gap] = Leaf { va:u64::MAX, entry:0 };
                    self.pair(m,true,&e);
                    m.leaves = pristine;
                }
                let last = m.leaves.len()-1;
                m.leaves.swap(n-1,last);
                self.pair(m,true,&e);
                m.leaves = pristine;
                let absent = m.tables.iter().position(|&pa|pa==0).unwrap();
                let missing = BASE+absent as u64*COUNT as u64*PAGE;
                for va in [0,BASE-PAGE,pristine[0].va,pristine[n-1].va,missing,STACK_TOP,
                           STACK_TOP+PAGE,STACK_TOP+PAGE-1,u64::MAX] {
                    m.leaves[n] = Leaf { va, entry:pristine[n-1].entry };
                    let (extra, _) = order(m);
                    self.pair(m,false,&extra);
                    self.stale += 1;
                }
                m.leaves = pristine;
            }
            self.pair(m,true,&e);
        }
    }

    // Per-thread CPU time of *host* code, not wall time, TSC, or VM timing.
    #[repr(C)]
    struct Time { sec: i64, nsec: i64 }
    extern "C" { fn clock_gettime(clock: i32, t: *mut Time) -> i32; }
    unsafe fn cpu_ns() -> u64 {
        let mut t = Time {sec:0,nsec:0};
        assert!(clock_gettime(3,&mut t)==0); // Linux CLOCK_THREAD_CPUTIME_ID
        (t.sec as u64)*1_000_000_000 + t.nsec as u64
    }
    unsafe fn bench(name: &str, m: &Map) {
        const N: usize = 1024;
        unsafe fn sample(run: unsafe fn(&Map)->bool, m: &Map) -> u64 {
            let f = black_box(run);
            let start = cpu_ns();
            for _ in 0..N { assert!(black_box(f(black_box(m)))); }
            cpu_ns() - start
        }
        let _ = (sample(Map::before,m), sample(Map::intact,m));
        let mut a = vec![];
        let mut b = vec![];
        let mut ratios = vec![];
        for i in 0..32 {
            let (x,y) = if i%2==0 { (sample(Map::before,m),sample(Map::intact,m)) }
                        else { let n=sample(Map::intact,m); (sample(Map::before,m),n) };
            a.push(x);
            b.push(y);
            ratios.push(x as f64/y as f64);
        }
        a.sort(); b.sort(); ratios.sort_by(f64::total_cmp);
        let median = |v:&[u64]| (v[15]+v[16]) as f64 / (2*N) as f64;
        println!("host-cpu {name} median-ns/check={:.1}->{:.1} paired-ratio median={:.3} min={:.3} max={:.3}",
                 median(&a),median(&b),(ratios[15]+ratios[16])/2.0,ratios[0],ratios[31]);
    }
    unsafe fn layout(s: &mut Stats, plan: &Plan, buf: &[u8], name: &str, deep: bool) {
        let mut m = Map::empty();
        m.build(buf.as_ptr(),plan).unwrap();
        let tables = m.tables.iter().filter(|&&pa|pa!=0).count();
        let count = plan.pages as usize + STACK_PAGES;
        assert_eq!(m.leaves.iter().filter(|p| p.entry != 0).count(),count);
        assert_eq!(order(&m).0.len(),1+3+tables+count+(4+tables)*COUNT);
        if !name.is_empty() {
            println!("layout {name} tables={tables} leaves={count} empty={} volatile={}",
                     tables*COUNT-count,(4+tables)*COUNT);
        }
        s.check(&mut m,deep);
        #[cfg(not(trace))]
        if matches!(name,"mountd"|"init"|"full") { bench(name,&m); }
        m.discard();
        HOST.with_borrow_mut(|h| {
            assert!(h.types[3..].iter().all(|&t|t==0));
            h.events.clear();
        });
    }

    pub(super) unsafe fn exercise() {
        let mut s = Stats::default();
        s.pair(&Map::empty(),false,&[0]);
        for arg in std::env::args().skip(1) {
            let bytes = std::fs::read(&arg).unwrap();
            let plan = super::os_early_elf_plan_v1(bytes.as_ptr(),bytes.len());
            assert!(plan.count != 0 && (1..=64).contains(&plan.pages));
            let name = std::path::Path::new(&arg).file_name().unwrap().to_str().unwrap();
            layout(&mut s,&plan,&bytes,name,name=="mountd");
        }
        // Synthetic *internal* plans only, not executable images. All 255
        // nonempty subsets of eight image tables, with 8 sorted pages per
        // selected table, plus two adjacent slots crossing a table boundary.
        let bytes = [0u8;MAX_LOADS * PAGE as usize];
        let empty = Load {address:0,offset:0,file_bytes:0,memory_bytes:0,flags:0};
        for mask in 1usize..=255 {
            let mut p = Plan {entry:0,count:0,pages:0,loads:[empty;MAX_LOADS]};
            for i in 0..IMAGE_TABLES {
                if mask & (1<<i)==0 {continue;}
                let k = p.count as usize;
                let j = if mask==255 {if i%2==0 {0} else {COUNT-8}}
                        else { (mask*31 + i*137)%(COUNT-7) };
                let address = BASE + (i*COUNT+j) as u64*PAGE;
                if k==0 {p.entry=address+600;}
                p.loads[k] = Load {
                    address,offset:k as u32 * PAGE as u32,file_bytes:640,
                    memory_bytes:8 * PAGE as u32,flags:[5,4,6][k%3],
                };
                p.pages+=8;
                p.count+=1;
            }
            let name = if mask==255 {"full"} else {""};
            layout(&mut s,&p,&bytes,name,mask==255);
        }
        let address = BASE + (COUNT as u64-1)*PAGE;
        let mut crossing = Plan {entry:address+600,count:1,pages:2,loads:[empty;MAX_LOADS]};
        crossing.loads[0] = Load {address,offset:0,file_bytes:640,memory_bytes:4097,flags:5};
        layout(&mut s,&crossing,&bytes,"crossing",true);
        assert_eq!(s.layouts,261);
        println!("layouts={} pairs={} pass={} reject={} changed-slot={} flags={} stale={} missing-owner={} expected-reads/side={} expected-owners/side={}",
                 s.layouts,s.compared,s.good,s.compared-s.good,s.slots,s.flags,s.stale,s.ownership,s.reads,s.owners);
    }
}
