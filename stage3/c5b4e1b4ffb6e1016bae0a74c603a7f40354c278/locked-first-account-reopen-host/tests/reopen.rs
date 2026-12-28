// Linux host only. Fixed synthetic, non-authentic first-account setup in a
// fresh private working directory. No device, password or session interfaces.
use first_account::{Deployment, Error, HomeLocation, Mount, Name, Status, View, Volume};
use first_setup::{Action, Allocation, Context, Failure, Owner, Pending, Stage};
use meridian_slot::ordered::{audit::Source, home::{self, catalogue as slot}, Binding, Exclusive, Location, Step};
use std::{fs::{self, File, Metadata, OpenOptions}, num::NonZeroU64, os::unix::{
    fs::{FileExt, MetadataExt, OpenOptionsExt}, io::AsRawFd
}};

const ACCOUNT: &[u8] = b"sample7";
const CLAIM: u64 = 510001;
const WHEN: u32 = 1798050428;
const ROOT: Volume = Volume { partuuid: [0x11; 16], fs_uuid: [0x22; 16] };
const HOME: Volume = Volume { partuuid: [0x33; 16], fs_uuid: [0x44; 16] };
const BLOCKS: u32 = 16384;

extern "C" { fn geteuid() -> u32; fn flock(fd: i32, op: i32) -> i32; }
fn uid() -> u32 {
    // No pointer or arguments; result is only used to refuse root/other owners.
    let id = unsafe { geteuid() };
    assert_ne!(id, 0);
    id
}
fn allocation() -> Allocation {
    Allocation { claim: CLAIM.try_into().unwrap(), record_generation: 41001.try_into().unwrap(),
        home_generation: 41002.try_into().unwrap(), prepare_time: WHEN, home_time: WHEN + 1,
        publish_time: WHEN + 2 }
}
fn matches_record(b: &[u8;120], d: Deployment) -> bool {
    &b[..5] == b"MFAC\x01" && b[5] == if d.home.is_some() { 2 } else { 1 } &&
        b[6..8] == [1,0] && b[8..16] == CLAIM.to_le_bytes() &&
        b[16..20] == 1000u32.to_le_bytes() && b[20..24] == 1000u32.to_le_bytes() &&
        b[24..32] == 0o700u64.to_le_bytes() &&
        b[32..48] == ROOT.partuuid && b[48..64] == ROOT.fs_uuid &&
        d.home.map_or(b[64..96] == [0;32], |h| b[64..80] == h.partuuid && b[80..96] == h.fs_uuid) &&
        &b[96..96+ACCOUNT.len()] == ACCOUNT && b[96+ACCOUNT.len()..].iter().all(|&x| x == 0)
}
// The only marker is an empty, exclusive-create file. It records consumption
// (or isolation), never a right to log in, write ordinary files or resume.
fn marker(name: &str) -> bool {
    OpenOptions::new().create_new(true).write(true).mode(0o600).open(name)
        .and_then(|f| f.sync_all()).and_then(|_| File::open(".")?.sync_all()).is_ok()
}
struct Image {
    path: &'static str, fd: File, dev: u64, ino: u64,
}
impl Image {
    fn fits(m: &Metadata, dev: u64, ino: u64) -> bool {
        m.is_file() && m.mode() & 0o7777 == 0o600 && m.uid() == uid() && m.nlink() == 1 &&
            m.len() == u64::from(BLOCKS) * 4096 && m.dev() == dev && m.ino() == ino
    }
    fn open(path: &'static str, rw: bool, dev: u64, ino: u64) -> Self {
        assert!(Self::fits(&fs::symlink_metadata(path).unwrap(), dev, ino));
        let fd = OpenOptions::new().read(true).write(rw).custom_flags(0x20000) // Linux O_NOFOLLOW
            .open(path).unwrap();
        // Borrow the open descriptor for LOCK_EX|LOCK_NB; close releases it.
        assert_eq!(unsafe { flock(fd.as_raw_fd(), 2 | 4) }, 0);
        let s = Self { path, fd, dev, ino };
        assert!(s.current());
        s
    }
    fn current(&self) -> bool {
        self.fd.metadata().is_ok_and(|m| Self::fits(&m, self.dev, self.ino)) &&
            fs::symlink_metadata(self.path).is_ok_and(|m| Self::fits(&m, self.dev, self.ino))
    }
}
struct Trial {
    images: Vec<Image>, d: Deployment, context: Context, case: u32, split: bool,
    reserved: bool, isolated: bool, injected: bool, live: bool,
    reads: u32, writes: [u32;2], flushes: [u32;2],
    // Count each independent verification before each of the three mutations.
    checks: [u32;3], phase: usize, before: u32,
}
impl Trial {
    fn valid(&self) -> bool {
        !self.isolated && self.live && self.images.iter().all(Image::current) &&
            self.d.validate(self.context.installed).is_ok() &&
            self.images.len() == 1 + usize::from(self.d.home.is_some())
    }
    fn route(&self, id: &Binding) -> Option<usize> {
        if !self.valid() { None } else if *id == self.context.disk.root { Some(0) }
        else if Some(*id) == self.context.disk.home { Some(1) } else { None }
    }
    fn mark(&mut self, step: usize) -> bool {
        if !self.reserved || self.total() != (step as u32) * 8 || self.checks[step] >= 2 {
            return false;
        }
        self.phase = step;
        self.before = 0;
        self.checks[step] += 1;
        true
    }
    fn total(&self) -> u32 { self.flushes.iter().sum() }
    fn writable(&self, i: usize) -> bool {
        let p = self.phase;
        self.reserved && self.checks[p] == 2 && self.total() / 8 == p as u32 &&
            i == usize::from(p == 1 && self.d.home.is_some())
    }
}
impl Owner for Trial {
    fn current(&mut self) -> Option<Context> {
        if self.case == 125 && self.total() == 24 { self.live = false; self.injected = true; }
        self.valid().then_some(self.context)
    }
    fn fresh(&mut self, n: Name, prior: Option<NonZeroU64>) -> bool {
        self.valid() && n.as_bytes() == ACCOUNT &&
            ((!self.reserved && prior.is_none() && self.total() == 0 &&
              !fs::exists("spent").unwrap()) ||
             (self.reserved && prior == NonZeroU64::new(CLAIM) && self.total() == 8))
    }
    fn lookup(&mut self, n: Name) -> bool { self.valid() && n.as_bytes() == ACCOUNT }
    fn reserve(&mut self, n: Name) -> Option<Allocation> {
        if !(self.case == 1 || self.case >= 101) || !self.fresh(n, None) || !marker("spent") {
            return None;
        }
        self.reserved = true;
        Some(allocation())
    }
    fn pending(&mut self) -> Option<Pending> { None } // never resume a pending setup
    fn quarantine(&mut self) {
        assert!(!self.isolated && self.images.iter().all(Image::current));
        self.isolated = true;
        assert!(marker("isolated"));
    }
}
impl slot::Authorized for Trial {
    fn authorize(&mut self, v: &slot::View, cmd: &slot::Command<'_>) -> bool {
        if !self.valid() || *v != self.context.disk { return false; }
        let a = allocation();
        match cmd {
            slot::Command::Read => true,
            slot::Command::Prepare { bytes, generation, unix_seconds } =>
                matches_record(bytes,self.d) && *generation == a.record_generation &&
                *unix_seconds == a.prepare_time && self.mark(0),
            slot::Command::Publish { pending, home, unix_seconds } =>
                matches_record(&pending.bytes, self.d) && pending.inode == if self.split {17} else {14} &&
                pending.generation == a.record_generation && pending.created == a.prepare_time &&
                home.inode == if self.d.home.is_some() {12} else if self.split {18} else {15} &&
                home.generation == a.home_generation && home.claim == a.claim &&
                *unix_seconds == a.publish_time && self.mark(2),
        }
    }
}
impl home::Authorized for Trial {
    fn authorize(&mut self, id: &Binding, req: &home::Request<'_>) -> Option<home::Grant> {
        let a = allocation();
        let expected = home::Request { account: ACCOUNT, claim: a.claim,
            generation: a.home_generation, unix_seconds: a.home_time, entry: home::Entry::Directory };
        if self.route(id) != Some(usize::from(self.d.home.is_some())) ||
            *req != expected || !self.mark(1) { return None; }
        Some(home::Grant::FirstAccount { pending: a.claim })
    }
}
impl Source for Trial {
    fn read(&mut self, id: &Binding, n: u32, out: &mut [u8;4096]) -> bool {
        let Some(i) = self.route(id) else { return false; };
        if n >= id.blocks { return false; }
        self.reads += 1;
        if (self.case == 129 && self.reads == 1) || (self.case == 130 && i == 1) ||
            ((131..=133).contains(&self.case) && self.total() == (self.case-130)*8) {
            self.injected = true;
            return false;
        }
        if self.images[i].fd.read_exact_at(out, u64::from(n)*4096).is_err() { return false; }
        if self.checks[self.phase] == 1 && self.phase as u32 * 8 == self.total() &&
            i == usize::from(self.phase == 1 && self.d.home.is_some()) {
            // Offline transport fault: the preimage read disagrees with the
            // checked copy. Only an inert label or the old group checksum.
            if n == 0 { self.before += 1; }
            if self.before == 2 && !self.injected {
                if n == 0 && self.case == 201 + self.phase as u32 {
                    out[1024+0x78] ^= 1;
                    self.injected = true;
                }
                if n == 1 && self.case == 211 + self.phase as u32 {
                    out[30] ^= 1;
                    self.injected = true;
                }
            }
        }
        self.route(id) == Some(i)
    }
}
impl Exclusive for Trial {
    fn read(&mut self, id: &Binding, n: u32, out: &mut [u8;4096]) -> bool {
        Source::read(self,id,n,out)
    }
    fn write(&mut self, id: &Binding, n: u32, bytes: &[u8;4096]) -> bool {
        let Some(i) = self.route(id) else { return false; };
        if n >= id.blocks || !self.writable(i) { return false; }
        self.writes[i] += 1;
        if self.images[i].fd.write_all_at(bytes, u64::from(n)*4096).is_err() { return false; }
        if self.case == 126 + self.phase as u32 && !self.injected {
            self.injected = true;
            return false;
        }
        self.route(id) == Some(i)
    }
    fn flush(&mut self, id: &Binding) -> bool {
        let Some(i) = self.route(id) else { return false; };
        if !self.writable(i) { return false; }
        self.flushes[i] += 1;
        if self.images[i].fd.sync_all().is_err() { return false; }
        if self.case == 100 + self.total() {
            self.injected = true;  // withhold acknowledgement after actual sync
            return false;
        }
        self.route(id) == Some(i)
    }
}
fn trial(b: bool, split: bool, case: u32, ids: &[u64]) -> Trial {
    let dir = fs::metadata(".").unwrap();
    assert_eq!(dir.uid(),uid());
    assert_eq!(dir.mode() & 0o7777,0o700);
    assert!(std::env::current_dir().unwrap().file_name().unwrap().to_str().unwrap().starts_with("locked-sample-"));
    assert!(!fs::exists("isolated").unwrap());
    let d = Deployment { root: ROOT, home: b.then_some(HOME) };
    let view = 1000 + 10 * u64::from(case);
    let mount = |vol: Volume| Mount { volume: vol, view_generation: view.try_into().unwrap(),
        mount_generation: (view + if vol == ROOT {1} else {2}).try_into().unwrap() };
    let bind = |m: Mount, location| Binding { partuuid: m.volume.partuuid, fs_uuid: m.volume.fs_uuid,
        blocks: BLOCKS, view, mount: m.mount_generation.get(), epoch: view + 3, location };
    let installed = View { root: mount(ROOT),
        home: d.home.map_or(HomeLocation::InRoot, |h| HomeLocation::Mounted(mount(h))) };
    let disk = slot::View { root: bind(mount(ROOT),Location::HomeInRoot),
        home: d.home.map(|h| bind(mount(h),Location::SeparateHome)), directory: 12, generation: 0 };
    let parent = slot::initial::Parent { inode: if b {2} else {13}, generation: 0 };
    let rw = case == 1 || case >= 101;
    let mut images = vec![Image::open("r.img",rw,dir.dev(),ids[0])];
    if b && case != 6 {
        assert_ne!(ids[0],ids[1]);
        images.push(Image::open("h.img",rw,dir.dev(),ids[1]));
    }
    Trial { images, d, split, context: Context { installed,disk,parent }, case,
        reserved: false, isolated: false, injected:false, live:true, reads:0, writes:[0;2],
        flushes:[0;2], checks:[0;3], phase:0, before:0 }
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (b, split) = match args[0].as_str() {
        "A" => (false,false), "B" => (true,false),
        "As" => (false,true), "Bs" => (true,true), _ => panic!()
    };
    let case = args[1].parse().unwrap();
    let ids: Vec<u64> = args[2..].iter().map(|s| s.parse().unwrap()).collect();
    let mut io = trial(b,split,case,&ids);
    let name = Name::parse(ACCOUNT).unwrap();
    let (action,wanted) = match case {
        0 => (Action::Inspect, Ok(Status::Unconfigured)),
        1 => (Action::Create(name), Ok(Status::Locked(name))),
        2 => (Action::Inspect, Ok(Status::Locked(name))),
        3 => (Action::Create(name), Err(Failure::Rejected(Error::AlreadyConfigured))),
        4 => (Action::Recover, Ok(Status::Locked(name))),
        5 => (Action::Inspect, Err(Failure::Rejected(Error::WrongMount))),
        6 if b => (Action::Inspect, Err(Failure::Rejected(Error::NotInstalled))),
        101..=124 => {
            let f = (case-101) as usize;
            let step = [Step::RecoveryFlag, Step::OpenLog, Step::Records, Step::Commit,
                Step::Checkpoint, Step::CloseLog, Step::Retire, Step::Clean][f%8];
            (Action::Create(name), Err(Failure::Quarantined(
                [Stage::Prepare,Stage::Directory,Stage::Publish][f/8],step)))
        }
        125 => (Action::Create(name), Err(Failure::Quarantined(Stage::Publish,Step::Verify))),
        126..=128 => (Action::Create(name), Err(Failure::Quarantined(
            [Stage::Prepare,Stage::Directory,Stage::Publish][(case-126) as usize],Step::RecoveryFlag))),
        129|130|201|211 => (Action::Create(name), Err(Failure::Rejected(Error::Io))),
        131..=133 => (Action::Create(name), Err(Failure::Quarantined(
            [Stage::Prepare,Stage::Directory,Stage::Publish][(case-131) as usize],Step::Clean))),
        202|212 => (Action::Create(name), Err(Failure::Quarantined(Stage::Prepare, Step::Verify))),
        203 => (Action::Create(name), Err(Failure::Quarantined(Stage::Directory, Step::Verify))),
        _ => panic!(),
    };
    let mut expected = io.d;
    if case == 5 { expected.root.fs_uuid = [0x77;16]; }
    let mut work = Box::new(home::Workspace::EMPTY);
    let outcome = first_setup::run(&mut io, expected, action, &mut work);
    let description = match outcome {
        Ok(Status::Locked(n)) if n == name => "Locked(sample7)".to_string(),
        other => format!("{other:?}"),
    };
    println!("{} case={} pid={} {} reads={} writes={:?} fsync={:?} reserved={} quarantine={} fault={}",
        args[0], case, std::process::id(), description, io.reads, io.writes, io.flushes,
        io.reserved,io.isolated,io.injected);
    assert_eq!(io.injected,case >= 101);
    assert_eq!(outcome,wanted);
    assert_eq!(io.isolated,matches!(wanted,Err(Failure::Quarantined(_, _))));
    assert_eq!(io.reserved,case == 1 || (case >= 101 && case != 129 && case != 130));
    let create = if split {32} else {29};
    let publish = if split {20} else {17};
    match case {
        0|2..=6|129|130|201|211 => { assert_eq!(io.writes,[0;2]); assert_eq!(io.total(),0); }
        1 => {
            assert_eq!(io.checks,[2;3]);
            assert_eq!(io.flushes,if b {[16,8]} else {[24,0]});
            assert_eq!(io.writes,if b {[create+publish,29]} else {[create*2+publish,0]});
        }
        101..=124 => assert_eq!(io.total(),case-100),
        125 => assert_eq!(io.total(),24),
        126..=128 => assert_eq!(io.total(),(case-126)*8),
        131..=133 => assert_eq!(io.total(),(case-130)*8),
        202|212 => { assert_eq!(io.writes,[create,0]); assert_eq!(io.total(),8); }
        203 => { assert_eq!(io.writes,if b {[create,29]} else {[2*create,0]}); assert_eq!(io.total(),16); }
        _ => unreachable!(),
    }
    if case == 5 || case == 6 { assert_eq!(io.reads,0); }
}
