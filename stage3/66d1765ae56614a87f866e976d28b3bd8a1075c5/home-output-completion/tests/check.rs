// Host-only transaction tests. No file, device, credentials, mount, login, FFI or guest.
#![forbid(unsafe_code)]
mod image;
use image::{Image, get};
use meridian_home::ordered::{Binding, Location, Error, Step, Exclusive};
use meridian_home::ordered::home::{Receipt, Home, Workspace, output::{self, Mode, Target, Owner, Phase, Storage, Service}};
use Mode::{Append, Replace};
use std::io::Write;
use std::num::{NonZeroU32 as N32, NonZeroU64 as N64};
type Page = [u8;4096];
const ID: Binding = Binding { partuuid: [1;16], fs_uuid: [2;16], blocks: 2048,
    location: Location::SeparateHome, view: 1, mount: 2, epoch: 3 };
const ZERO: Page = [0;4096];

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Case {
    Normal, Revoke(u8), Abort, Drop, Empty, ZeroChunk, Chunk257, Overflow,
    BadTime, Stale, FailRead(usize), Mismatch(usize), FailWrite(usize), FailFlush(usize),
}
#[derive(Default, Copy, Clone, Debug, PartialEq, Eq)]
struct Counts { read: usize, write: usize, flush: usize, phases: u8 }

struct Fixture<'a> {
    pages: Image, case: Case, target: Target, before: Option<&'a [u8]>,
    version: u64, after: Vec<u8>, time: u32, ops: Counts, trace: Vec<u8>,
}
impl Fixture<'_> {
    fn trace(&mut self, op: u8, block: u32) {
        assert!(block < ID.blocks);
        self.trace.push(op);
        self.trace.extend_from_slice(&block.to_le_bytes());
    }
}
impl Exclusive for Fixture<'_> {
    fn read(&mut self, id: &Binding, n: u32, page: &mut Page) -> bool {
        assert_eq!(*id, ID);
        self.trace(b'R', n);
        self.ops.read += 1;
        if self.case == Case::FailRead(self.ops.read) { return false; }
        *page = *self.pages.get(&n).unwrap_or(&ZERO);
        if self.case == Case::Mismatch(self.ops.read) {
            assert_eq!((n, self.ops.flush), (1033, 8));
            page[0] ^= 1;
        }
        true
    }
    fn write(&mut self, id: &Binding, n: u32, page: &Page) -> bool {
        assert_eq!(*id, ID);
        assert_eq!(self.ops.phases, 3);
        self.trace(b'W', n);
        self.trace.extend_from_slice(page);
        self.ops.write += 1;
        if self.case == Case::FailWrite(self.ops.write) { return false; }
        self.pages.insert(n, *page);
        true
    }
    fn flush(&mut self, id: &Binding) -> bool {
        assert_eq!(*id, ID);
        self.trace(b'F', 0);
        self.ops.flush += 1;
        self.case != Case::FailFlush(self.ops.flush)
    }
}
impl Service for Fixture<'_> {
    fn authorize(&mut self, id: &Binding, target: &Target, phase: Phase<'_>) -> Option<Owner> {
        assert_eq!((*id, *target), (ID, self.target));
        assert_eq!(self.ops.write, 0);
        self.ops.phases += 1;
        match (self.ops.phases, phase) {
            (1,Phase::Stage) => assert_eq!(self.ops.read, 0),
            (2,Phase::Resume) => (),
            (3,Phase::Publish {previous, bytes, unix_seconds}) => {
                assert_eq!((bytes, unix_seconds), (self.after.as_slice(), self.time));
                assert_eq!(previous.as_ref().map(|p| p.bytes), self.before);
                if let Some(p) = previous {
                    assert_eq!((p.inode,p.generation.get(),p.version), (13,100,self.version));
                }
            }
            _ => panic!("unexpected phase"),
        }
        self.trace(b'A', self.ops.phases.into());
        if self.case == Case::Revoke(self.ops.phases) { return None; }
        // Fixed inert service fixture only; not a system grant or a login.
        Some(Owner { uid: 1000, gid: 1000, session: N64::new(8).unwrap(),
            home: Home { inode: 12, generation: N32::new(23).unwrap(), claim: N64::new(42).unwrap() },
            creation_generation: N32::new(if self.before.is_some() { 101 } else { 100 }).unwrap() })
    }
}

fn run(f: &mut Fixture<'_>, data: &[u8]) -> Result<Option<Receipt>, Error> {
    let mut storage = Storage::EMPTY;
    let mut work = Workspace::EMPTY;
    let mut w = output::stage(f, &ID, f.target, &mut storage, &mut work)?;
    let stage = f.ops;
    if f.case == Case::Stale {
        f.pages = image::with_version(f.pages.clone(), f.version + 1);
    }
    if f.case != Case::Empty {
        for part in data.chunks(256) { assert_eq!(w.write(part), Ok(part.len())); }
        let invalid: Option<&[u8]> = match f.case {
            Case::ZeroChunk => Some(&[]), Case::Chunk257 => Some(&[0;257]),
            Case::Overflow => Some(&[0]), _ => None,
        };
        if let Some(bytes) = invalid {
            assert!(w.write(bytes).is_err());
            assert!(w.write(b"retry").is_err());
        }
    }
    if f.case == Case::Drop {
        drop(w);
        assert_eq!(stage, f.ops);
        return Ok(None);
    }
    let publish = f.case != Case::Abort;
    #[cfg(compact)]
    let res = w.finish(f, publish, f.time, &mut work);
    #[cfg(not(compact))]
    let res = {
        use output::Change::*;
        w.finish_detailed(f, publish, f.time, &mut work).map(|value| value.map(|done| {
            assert_eq!(f.case, Case::Normal);
            let expected = match (f.before, f.target.mode) {
                (None, _) => Created,
                (Some(old),Replace) => Replaced {previous_bytes: old.len() as u32},
                (Some(old),Append) => Appended {previous_bytes: old.len() as u32},
            };
            let inode = &f.pages[&4][3072..3328];
            let readback = u64::from(get(inode,36)) | (u64::from(get(inode,152)) << 32);
            assert_eq!((done.change,done.version,readback), (expected,f.version+1,f.version+1));
            done.receipt
        }))
    };
    if matches!(f.case,Case::Abort|Case::Empty|Case::ZeroChunk|Case::Chunk257|Case::Overflow) {
        assert_eq!(stage, f.ops);
    }
    res
}

fn test(p: &Image, old: Option<&[u8]>, mode: Mode, data: &[u8], case: Case) -> (Image, Counts) {
    let file = &p[&4][3072..3328];
    let version = u64::from(get(file,36)) | (u64::from(get(file,152)) << 32);
    let sequence = u32::from_be_bytes(p[&9][24..28].try_into().unwrap());
    let time = if case == Case::BadTime { 1 } else { 100 + sequence };
    let mut after = if mode == Append { old.unwrap_or_default().to_vec() } else { vec![] };
    after.extend_from_slice(data);
    let mut f = Fixture { pages:p.clone(), case, target:Target::new(b"alice",b"memo.txt",mode).unwrap(),
        before:old, version, after, time, ops:Counts::default(), trace:vec![] };
    let res = run(&mut f, data);
    match case {
        Case::Normal => {
            let receipt = res.unwrap().unwrap();
            assert_eq!((receipt.sequence,receipt.inode,receipt.generation.get(),receipt.bytes),
                       (sequence,13,100,f.after.len() as u32));
            assert_eq!((f.ops.flush,f.ops.phases), (8,3));
            let raw = &f.pages[&4][3072..3328];
            assert_eq!((get(raw,4),get(raw,60),get(raw,100)), (receipt.bytes,1033,100));
            let got = &f.pages[&1033];
            assert_eq!(&got[..f.after.len()], f.after);
            assert!(got[f.after.len()..].iter().all(|&v| v == 0));
            assert_eq!(u32::from_be_bytes(f.pages[&9][24..28].try_into().unwrap()), sequence+1);
            eprintln!("PASS mode={mode:?} previous={:?} final={} version={} sequence={sequence} {:?}",
                old.map(|b| b.len()), f.after.len(), version+1, f.ops);
        }
        Case::Abort | Case::Drop => { assert_eq!(res, Ok(None)); assert_eq!(f.ops.write,0); }
        Case::FailFlush(_) | Case::FailWrite(_) => assert!(matches!(res,Err(Error::Unconfirmed(_)))),
        Case::FailRead(which) | Case::Mismatch(which) => {
            assert_eq!(f.ops.read, which);
            if f.ops.write > 0 {
                assert!(matches!(res,Err(Error::Unconfirmed(_))));
                if matches!(case,Case::Mismatch(_)) { assert_eq!(res,Err(Error::Unconfirmed(Step::Verify))); }
            } else { assert!(matches!(res, Err(Error::Rejected(_)))); }
        }
        _ => {
            assert!(matches!(res,Err(Error::Rejected(_))), "{case:?}: {res:?}");
            assert_eq!((f.ops.write,f.ops.flush), (0,0));
        }
    }
    if f.ops.write == 0 && case != Case::Stale { assert!(f.pages == *p); }
    // Stream operations, block indices, exact writes, compact result and occupied pages to sha256sum.
    let mut out = std::io::stdout().lock();
    writeln!(out,"{mode:?} {case:?} {res:?} {:?} {}",f.ops,f.trace.len()).unwrap();
    out.write_all(&f.trace).unwrap();
    for (block, bytes) in &f.pages {
        out.write_all(&block.to_le_bytes()).unwrap(); out.write_all(bytes).unwrap();
    }
    (f.pages, f.ops)
}
fn main() {
    let p = image::fresh();
    let (q,created) = test(&p,None,Replace,b"alpha",Case::Normal);
    let (q2,created_append) = test(&p,None,Append,b"alpha",Case::Normal);
    assert!(q == q2);
    let (r,updated) = test(&q,Some(b"alpha"),Append,b"bet",Case::Normal);
    let (s,_) = test(&r,Some(b"alphabet"),Replace,b"12345678",Case::Normal);
    let (t,_) = test(&s,Some(b"12345678"),Replace,b"short",Case::Normal);
    test(&t,Some(b"short"),Replace,b"short",Case::Normal);
    let (_,replaced) = test(&q,Some(b"alpha"),Replace,b"alpha+",Case::Normal);
    test(&q,Some(b"alpha"),Append,&[9;4091],Case::Normal);
    test(&image::with_version(q.clone(),u32::MAX as u64),Some(b"alpha"),Replace,b"wide",Case::Normal);
    for (base,old,mode,chunk,ok) in [
        (&p,None,Replace,b"alpha".as_slice(),created),
        (&p,None,Append,b"alpha".as_slice(),created_append),
        (&q,Some(b"alpha".as_slice()),Replace,b"alpha+".as_slice(),replaced),
        (&q,Some(b"alpha".as_slice()),Append,b"bet".as_slice(),updated),
    ] {
        for c in [Case::Revoke(1),Case::Revoke(2),Case::Revoke(3),Case::Abort,Case::Drop,
                  Case::Empty,Case::ZeroChunk,Case::Chunk257,Case::BadTime] {
            test(base,old,mode,chunk,c);
        }
        let retained = if mode == Append { old.map_or(0,<[u8]>::len) } else { 0 };
        test(base,old,mode,&vec![7;4096-retained],Case::Overflow);
        for i in 1..=ok.read { test(base,old,mode,chunk,Case::FailRead(i)); }
        for i in 1..=ok.write { test(base,old,mode,chunk,Case::FailWrite(i)); }
        for i in 1..=ok.flush { test(base,old,mode,chunk,Case::FailFlush(i)); }
        test(base,old,mode,chunk,Case::Mismatch(ok.read));
        eprintln!("PASS no receipt mode={mode:?} existing={} veto_or_abort=10 fail_each={ok:?} last_read_mismatch=1", old.is_some());
    }
    test(&q,Some(b"alpha"),Append,b"bet",Case::Stale);
    test(&q,Some(b"alpha"),Replace,b"xyz",Case::Stale);
    eprintln!("PASS stale original rejected for both modes; no guest, device, mounted volume, login or executable path");
}
