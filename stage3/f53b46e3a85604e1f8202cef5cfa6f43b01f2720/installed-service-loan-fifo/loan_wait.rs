// Archive-only host regression. Compile against the unchanged production
// module, with scalar queue/timing events. No grants, IPC, storage or guest.
mod loan {
    include!(concat!(env!("MRD_SRC"), "/src/kernel/installed_loan_wait.rs"));
}
use loan::{Completion::*, Wait};
use std::cell::Cell;

const BYTES: [u64;2] = [184,120];
fn read(i: usize) -> loan::Read {
    loan::Read { serial: 10+i as u64, generation: 20+i as u64, end: 100 }
}

fn begin(target: usize, mask: u32) -> Wait {
    Wait::begin(9,target,if target == 1 { 1 } else { 3 }, |i,n| {
        assert_eq!(u64::from(n),BYTES[i]);
        (mask & (1<<i) != 0).then(|| read(i))
    })
}

fn idle(w: &mut Wait, target: usize) {
    assert!(!w.defer(9,target,|| panic!("unexpected clock"),|_,_| panic!("unexpected lookup")));
}

fn turn(w: &mut Wait, target: usize, phases: [u8;2]) -> bool {
    let asked = Cell::new([false;2]);
    let yes = w.defer(9,target,|| (0,100),|i,serial| {
        let mut v = asked.get();
        assert!(!v[i]);
        v[i] = true;
        asked.set(v);
        assert_eq!(serial,(phases[i] == 3).then_some(read(i).serial));
        Some(read(i).generation)
    });
    assert_eq!(asked.get(),phases.map(|n| n != 0));
    assert_eq!(yes,phases != [0;2]);
    yes
}

fn admission() {
    let mut count = 0;
    for ticket in [0,1,u64::MAX] {
        for target in [0,1,2,3,usize::MAX] {
            for ready in (0..8).chain([u32::MAX]) {
                for mask in 0..4 {
                    let ok = ticket != 0 && matches!((target,ready),(1,1)|(2,3));
                    let mut calls = 0;
                    let mut w = Wait::begin(ticket,target,ready,|i,n|{
                        assert!(ok && i < target);
                        assert_eq!(u64::from(n),BYTES[i]);
                        calls += 1;
                        (mask & (1<<i) != 0).then(|| read(i))
                    });
                    assert_eq!(calls,if ok { target } else { 0 });
                    let have = ok && mask & ready != 0;
                    assert_eq!(w.defer(ticket,target,|| { assert!(have); (0,100) },|i,s| {
                        assert!(have && mask & (1<<i) != 0);
                        assert_eq!(s,Some(read(i).serial));
                        Some(read(i).generation)
                    }),have);
                    if !have { idle(&mut w,target); }
                    count += 1;
                }
            }
        }
    }
    println!("admission combinations={count}");
}

fn boundaries() {
    let mut count = 0;
    for (target,i) in [(1,0),(2,0),(2,1)] {
        for bad in 0..4 {
            let mut r = read(i);
            match bad { 0=> r.serial=0, 1=> r.generation=0, 2=> r.end=0, _=> r.end=u64::MAX }
            let mut opt = Some(r);
            let mut w = Wait::begin(9,target,if target==1{1}else{3},
                |n,_| if i==n { opt.take() } else { None });
            idle(&mut w,target);
            count += 1;
        }
        for now in [0,1,99,100,101,u64::MAX-101,u64::MAX-1,u64::MAX] {
            for end in [1,2,99,100,101,u64::MAX-1] {
                for hz in [0,1,99,100,101,u32::MAX] {
                    let mut w = Wait::begin(9,target,if target==1{1}else{3},
                        |n,_| (n==i).then(|| loan::Read { end, ..read(n) }));
                    let expect = now<end && u128::from(now)+u128::from(hz) >= u128::from(end);
                    assert_eq!(w.defer(9,target,|| (now,hz),|n,_| Some(read(n).generation)),expect);
                    if !expect { idle(&mut w,target); }
                    count += 1;
                }
            }
        }
        for (ticket,service) in [(0,target),(8,target),(9,0),(9,3-target)] {
            let mut w = begin(target,1<<i);
            assert!(!w.defer(ticket,service,|| panic!(),|_,_| panic!()));
            idle(&mut w,target);
            count += 1;
        }
        for actual in [None,Some(0),Some(read(i).generation+1)] {
            for phase in 0..3 {
                let mut w = begin(target,1<<i);
                if phase>0 { w.finish(i,read(i).serial,read(i).generation,Read(BYTES[i])); }
                if phase>1 { w.finish(i,23,read(i).generation,EmptyStop); }
                assert!(!w.defer(9,target,|| (0,100),|_,_| actual));
                idle(&mut w,target);
                count += 1;
            }
        }
        for bad in 0..12 {
            let mut w = begin(target,1<<i);
            let (s,g) = (read(i).serial,read(i).generation);
            if bad>=6 { w.finish(i,s,g,Read(BYTES[i])); }
            match bad {
                0 => w.finish(i,s,g,Read(BYTES[1-i])),
                1 => w.finish(i,s,g,Read(BYTES[i]-1)),
                2 => w.finish(i,s+1,g,Read(BYTES[i])),
                3 => w.finish(i,s,g+1,Read(BYTES[i])),
                4 => w.finish(i,s,g,Failed),
                5 => w.finish(i,s+1,g,EmptyStop),
                6 => w.finish(i,s,g,Read(BYTES[i])),
                7 => w.finish(i,s,g,EmptyStop),
                8 => w.finish(i,s-1,g,EmptyStop),
                9 => w.finish(i,s+1,g+1,EmptyStop),
                10 => w.finish(i,s+1,g,Failed),
                _ => { w.finish(i,s+1,g,EmptyStop); w.finish(i,s+2,g,EmptyStop); }
            }
            idle(&mut w,target);
            count += 1;
        }
    }
    println!("deadline, retirement and wrong completion cases={count}");
}

fn traces() {
    // Exhaust all length-four prefixes over nine event types. Relative
    // to a FIFO pass, a worker may finish READ, resolve the STOP poll,
    // retire/cancel, or fail. Event 8 changes neither (unrelated/idle).
    let mut cases = 0;
    let mut passed = 0;
    for (target,mask) in [(1,1),(2,1),(2,2),(2,3)] {
        for mut code in 0..9u32.pow(4) {
            let mut w = begin(target,mask);
            let mut p = [if mask&1!=0 {3} else {0}, if mask&2!=0 {3} else {0}];
            for round in 0..4 {
                if !turn(&mut w,target,p) { break; }
                passed += 1;
                let event = code%9;
                code /= 9;
                let i = event as usize%2;
                let r = read(i);
                match event/2 {
                    0 => {
                        w.finish(i,r.serial,r.generation,Read(BYTES[i]));
                        p[i] = if p[i]==3 {2} else {0};
                    }
                    1 => {
                        w.finish(i,30+round,r.generation,EmptyStop);
                        p[i] = if p[i]==2 {1} else {0};
                    }
                    2 => { w.retire(i); p[i]=0; }
                    3 => { w.finish(i,r.serial,r.generation,Failed); p[i]=0; }
                    _ => { w.finish(2,44,1,Failed); w.retire(2); }
                }
            }
            idle(&mut w,target);
            // Neither an unrelated later read nor a delayed completion
            // re-arms a withdrawn wait or adds a fifth pass.
            w.finish(0,31,20,Read(184));
            w.finish(1,32,21,Read(120));
            idle(&mut w,target);
            cases += 1;
        }
    }
    println!("event traces={cases} deferred FIFO passes={passed} maximum=4");
}

fn independent() {
    for first in [0,1] {
        let other = 1-first;
        let mut w = begin(2,3);
        let r = read(first);
        turn(&mut w,2,[3,3]);
        w.finish(first,r.serial,r.generation,Read(BYTES[first]));
        let mut p = [3,3];
        p[first]=2;
        turn(&mut w,2,p);
        w.finish(first,12,r.generation,EmptyStop);
        w.retire(first);
        p[first]=0;
        turn(&mut w,2,p);
        let r = read(other);
        w.finish(other,r.serial,r.generation,Read(BYTES[other]));
        p[other]=2;
        turn(&mut w,2,p);
        w.finish(other,13,r.generation,EmptyStop);
        idle(&mut w,2);
        let mut w = begin(2,3);
        assert!(w.defer(9,2,|| (1,100),|i,_| (i!=first).then_some(read(i).generation)));
        turn(&mut w,2,[if first==0{0}else{3},if first==1{0}else{3}]);
        w.retire(other);
        idle(&mut w,2);
        let mut w = Wait::begin(9,2,3,|i,_|Some(loan::Read{end:if i==first{50}else{100},..read(i)}));
        assert!(w.defer(9,2,|| (50,100),|i,_|Some(read(i).generation)));
        assert!(w.defer(9,2,|| (99,100),|i,_|{assert_eq!(i,other);Some(read(i).generation)}));
        assert!(!w.defer(9,2,|| (100,100),|_,_|panic!()));
        idle(&mut w,2);
    }
    println!("dual per-role receipt/retirement/expiry scenarios=6");
}

fn main() {
    admission(); boundaries(); traces(); independent();
    println!("PASS: host scheduling hints only; no deployed service or I/O");
}
