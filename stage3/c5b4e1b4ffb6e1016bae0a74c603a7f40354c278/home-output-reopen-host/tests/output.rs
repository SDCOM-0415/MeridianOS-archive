// Only the lower offline transaction in meridian_home. This host mock
// is neither a provider grant, a login, nor a way to open arbitrary files.
use meridian_home::{ordered::{audit::Source, home::{self, catalogue as slot,
    output::{self, Mode, Owner, Phase, Service, Storage, Target}, Home, Receipt, Workspace},
    Binding, Error, Exclusive, Location, Step}, Status};
use std::{fs::{self, File, Metadata, OpenOptions}, os::unix::{
    fs::{FileExt, MetadataExt, OpenOptionsExt}, io::AsRawFd
}};

const UNAME: &[u8] = b"sample7";
const LEAF: &[u8] = b"report.txt";
const FIRST: &[u8] = b"hello\n";
const EXTRA: &[u8] = b"world\n";
const SHORT: &[u8] = "子午\n".as_bytes();
const BLOCKS: u32 = 16384;
const WHEN: u32 = 1798050438;
const TEST_GEN: u32 = 52000;
type Page = [u8;4096];
type ResultTx = Result<Option<Receipt>,Error>;

extern "C" { fn geteuid() -> u32; fn flock(fd: i32, op: i32) -> i32; }

fn uid() -> u32 {
    // No arguments; only to reject root or a foreign file.
    let n = unsafe { geteuid() };
    assert_ne!(n,0);
    n
}

struct Image { name: &'static str, file: File, dev: u64, inode: u64, mode: u32 }

impl Image {
    fn same(m: &Metadata, dev: u64, inode: u64, mode: u32) -> bool {
        m.is_file() && m.nlink() == 1 && m.uid() == uid() && m.mode() & 0o7777 == mode &&
        m.dev() == dev && m.ino() == inode && m.len() == u64::from(BLOCKS) * 4096
    }
    fn open(name: &'static str, dev: u64, inode: u64, mode: u32, write: bool) -> Self {
        assert!(!write || mode == 0o600);
        assert!(Self::same(&fs::symlink_metadata(name).unwrap(),dev,inode,mode));
        let file = OpenOptions::new().read(true).write(write).custom_flags(0x20000) // Linux O_NOFOLLOW
            .open(name).unwrap();
        // Borrow the descriptor for LOCK_EX | LOCK_NB; release on close.
        assert_eq!(unsafe { flock(file.as_raw_fd(),2|4) },0);
        let img = Self { name, file, dev, inode, mode };
        assert!(img.current());
        img
    }
    fn current(&self) -> bool {
        let valid = |m: Metadata| Self::same(&m,self.dev,self.inode,self.mode);
        self.file.metadata().is_ok_and(valid) && fs::symlink_metadata(self.name).is_ok_and(valid)
    }
}

// These exclusive-create empty test markers prevent reuse in this directory;
// they carry no authority or inputs to a filesystem operation.
fn mark(name: &str) {
    OpenOptions::new().create_new(true).write(true).mode(0o600)
        .open(name).unwrap().sync_all().unwrap();
    File::open(".").unwrap().sync_all().unwrap();
}

fn pattern() -> Vec<u8> { (0u8..=255).cycle().take(4096).collect() }
fn home_pin(b: bool) -> Home {
    Home { inode: if b {12} else {15}, generation: 41002.try_into().unwrap(),
        claim: 510001.try_into().unwrap() }
}

// Immutable, synthetic inputs, fixed separately from what the image reports.
struct Sample {
    case: u32, mode: Mode, version: u32, at: u32, fault: u32,
    old: Vec<u8>, chunk: Vec<u8>, expected: Vec<u8>,
}
impl Sample {
    fn new(case: u32) -> Self {
        let (mode,version,chunk) = match case {
            0 => (Mode::Replace,0,vec![]), // metadata-only inspection
            1|31..=40 => (Mode::Replace,0,FIRST.to_vec()),
            7 => (Mode::Append,0,FIRST.to_vec()),
            2|10..=22|41..=50 => (Mode::Append,1,EXTRA.to_vec()),
            3 => (Mode::Replace,2,pattern()),
            4 => (Mode::Append,3,EXTRA.to_vec()),
            5 => (Mode::Replace,3,SHORT.to_vec()),
            6 => (Mode::Append,4,pattern()[SHORT.len()..].to_vec()),
            23|51..=60 => (Mode::Replace,1,SHORT.to_vec()),
            24 => (Mode::Replace,1,vec![]),
            25 => (Mode::Append,0,b"stale\n".to_vec()),
            26 => (Mode::Append,1,b"stale\n".to_vec()),
            27 => (Mode::Replace,2,b"stale\n".to_vec()),
            _ => panic!("unknown case"),
        };
        let at = WHEN + match case {20 => 0, 25..=27 => 10, _ => version};
        let old = match version {
            0 => vec![], 1 => FIRST.to_vec(), 2 => [FIRST,EXTRA].concat(),
            3 => pattern(), 4 => SHORT.to_vec(), _ => unreachable!(),
        };
        let expected = if mode == Mode::Append { [old.as_slice(),&chunk].concat() } else { chunk.clone() };
        let fault = if case > 30 { (case-1)%10+1 } else { 0 };
        Self { case,mode,version,at,fault,old,chunk,expected }
    }
}

#[derive(Clone,Copy,PartialEq,Eq)]
enum State { Inspect, Ready, Open, Closed, Resumed, Publish, Isolated }
struct Mock {
    sample: Sample, view: slot::View, files: Vec<Image>, state: State,
    reads: [u32;2], writes: [u32;2], flushes: [u32;2], calls: [u32;3],
    issued: Vec<u32>, faulted: bool, final_reads: u32,
}

impl Mock {
    fn open(b: bool, sample: Sample, ids: &[u64]) -> Self {
        let wd = fs::metadata(".").unwrap();
        assert_eq!(wd.uid(),uid());
        assert_eq!(wd.mode() & 0o7777,0o700);
        assert!(std::env::current_dir().unwrap().file_name().unwrap().to_str().unwrap()
            .starts_with("locked-sample-home-"));
        assert!(!fs::exists("isolated").unwrap());
        let n = sample.case;
        let dev = wd.dev();
        assert_eq!(ids.len(),1+usize::from(b));
        let mut files = vec![Image::open("r.img",dev,ids[0],if b {0o400} else {0o600},!b && n!=0)];
        if b {
            assert_ne!(ids[0],ids[1]);
            files.push(Image::open("h.img",dev,ids[1],0o600,n!=0));
        }
        if n != 0 { mark(&format!("used-{n}")); }
        let stamp = 10000 + 10 * u64::from(n);
        let link = |x, location, k| Binding { partuuid: [x;16], fs_uuid: [x+0x11;16],
            blocks: BLOCKS, location, view: stamp, mount: stamp+k, epoch: stamp+3 };
        let view = slot::View { directory:12, generation:0, root:link(0x11,Location::HomeInRoot,1),
            home: b.then(|| link(0x33,Location::SeparateHome,2)) };
        Self { sample,view,files,state:State::Inspect,reads:[0;2],writes:[0;2],flushes:[0;2],
            calls:[0;3],issued:vec![],faulted:false,final_reads:0 }
    }
    fn output(&self) -> Binding { self.view.home.unwrap_or(self.view.root) }
    fn separate(&self) -> bool { self.view.home.is_some() }
    fn live(&self) -> bool {
        self.state != State::Isolated && !self.faulted && self.files.iter().all(Image::current)
    }
    fn route(&self, id: &Binding) -> usize {
        assert!(self.live());
        if self.state != State::Inspect { assert_eq!(*id,self.output()); }
        if *id == self.view.root { 0 }
        else { assert_eq!(Some(*id),self.view.home); 1 }
    }
    fn fail(&mut self) -> bool {
        assert!(!self.faulted);
        self.faulted = true;
        false
    }
    // Hold only the staged transaction across the pause. Another process
    // using its own complete transaction must finish before we reacquire.
    fn pause(&mut self, work: &mut Workspace) {
        use std::io::{self, Write};
        assert!(self.state == State::Open && self.live());
        let fixed: Vec<_> = self.files.iter().map(|m| (m.name,m.dev,m.inode,m.mode)).collect();
        self.files.clear(); // drop locks and descriptors; keep no page loans
        println!("staged no-lock");
        io::stdout().flush().unwrap();
        let mut line = String::new();
        io::stdin().read_line(&mut line).unwrap();
        assert_eq!(line,"resume\n");
        assert!(!fs::exists("isolated").unwrap());
        for (name,dev,inode,mode) in fixed {
            self.files.push(Image::open(name,dev,inode,mode,mode==0o600));
        }
        self.state = State::Inspect;
        self.check_metadata(work);
    }
    fn check_metadata(&mut self, work: &mut Workspace) {
        let v = self.view;
        let id = self.output();
        let slot::Slot::Published(r) = slot::execute(self,&v,&slot::Command::Read,work).unwrap()
            else { panic!("not the locked fixture") };
        assert_eq!((r.inode,r.generation.get()),(14,41001));
        // The actual slot decoder verifies the locked state, mode, owner
        // and embedded volume identities. Also pin the fixture fields.
        assert_eq!(&r.bytes[..5],b"MFAC\x01");
        assert_eq!(r.bytes[5],1+u8::from(self.separate()));
        assert_eq!(&r.bytes[6..8],&[1,0]);
        assert_eq!(&r.bytes[8..16],&510001u64.to_le_bytes());
        assert_eq!(&r.bytes[96..103],UNAME);
        assert!(r.bytes[103..].iter().all(|&x| x==0));
        assert_eq!(home::lookup(self,&id,UNAME,work).unwrap(),Some(home_pin(self.separate())));
        self.state = State::Ready;
    }
}
impl slot::Authorized for Mock {
    fn authorize(&mut self, view:&slot::View, cmd:&slot::Command<'_>) -> bool {
        self.state == State::Inspect && *view == self.view && *cmd == slot::Command::Read && self.live()
    }
}
impl Source for Mock {
    fn read(&mut self,id:&Binding,n:u32,out:&mut Page)->bool { Exclusive::read(self,id,n,out) }
}

impl Exclusive for Mock {
    fn read(&mut self,id:&Binding,n:u32,out:&mut Page)->bool {
        let i=self.route(id);
        assert!(n<id.blocks);
        self.reads[i]+=1;
        if (self.sample.case==21 && self.state==State::Open) ||
            (self.sample.case==22 && self.state==State::Resumed) { return self.fail(); }
        if self.issued.len()==8 {
            self.final_reads+=1;
            // First read verifies the clean superblock. Second starts the
            // final checked-page pass, after all writes and all eight syncs.
            if self.sample.fault==10 && self.final_reads==2 { return self.fail(); }
        }
        self.files[i].file.read_exact_at(out,u64::from(n)*4096).unwrap();
        self.route(id)==i
    }
    fn write(&mut self,id:&Binding,n:u32,bytes:&Page)->bool {
        let i=self.route(id);
        self.writes[i]+=1;
        assert!(self.state==State::Publish && self.sample.case!=0 && n<id.blocks);
        assert_eq!(i,usize::from(self.separate()));
        self.files[i].file.write_all_at(bytes,u64::from(n)*4096).unwrap();
        if self.sample.fault==9 { return self.fail(); } // lost first write acknowledgement
        self.route(id)==i
    }
    fn flush(&mut self,id:&Binding)->bool {
        let i=self.route(id);
        self.flushes[i]+=1;
        assert!(self.state==State::Publish && self.sample.case!=0);
        assert_eq!(i,usize::from(self.separate()));
        self.files[i].file.sync_all().unwrap();
        self.issued.push(self.writes[i]);
        if self.sample.fault==self.flushes[i] { return self.fail(); } // sync done; ACK withheld
        self.route(id)==i
    }
}

impl Service for Mock {
    fn authorize(&mut self, id:&Binding,target:&Target,phase:Phase<'_>)->Option<Owner> {
        assert!(self.live() && self.sample.case!=0 && *id==self.output());
        let s=&self.sample;
        assert_eq!(*target,Target::new(UNAME,LEAF,s.mode).unwrap());
        let pin=home_pin(self.separate());
        match phase {
            Phase::Stage => {
                assert!(self.state==State::Ready);
                self.calls[0]+=1;
                if s.case==17 { return None; }
                self.state=State::Open;
            }
            Phase::Resume => {
                assert!(self.state==State::Closed);
                self.calls[1]+=1;
                if s.case==18 { return None; }
                self.state=State::Resumed;
            }
            Phase::Publish {previous,bytes,unix_seconds} => {
                assert!(self.state==State::Resumed);
                self.calls[2]+=1;
                assert_eq!(unix_seconds,s.at);
                assert_eq!(bytes,s.expected);
                match previous {
                    None => assert_eq!(s.version,0),
                    Some(old) => {
                        assert_eq!((old.inode,old.generation.get()),(pin.inode+1,TEST_GEN+1));
                        assert_eq!(old.version,u64::from(s.version));
                        assert_eq!(old.bytes,s.old);
                    }
                }
                if s.case==19 { return None; }
                self.state=State::Publish;
            }
        }
        // Non-authentic test values in this disposable file's namespace.
        // No Session/Grant/Plan, device owner, login or registration.
        Some(Owner {uid:1000,gid:1000,session:(self.view.root.view+4).try_into().unwrap(),
            home:pin,creation_generation:(TEST_GEN+s.case).try_into().unwrap()})
    }
}

fn transaction(io:&mut Mock,work:&mut Workspace)->ResultTx {
    let id=io.output();
    let case=io.sample.case;
    let t=Target::new(UNAME,LEAF,io.sample.mode).unwrap();
    let mut storage=Box::new(Storage::EMPTY);
    let mut w=output::stage(io,&id,t,&mut storage,work)?;
    match case {
        11 => { w.write(EXTRA)?; drop(w); return Ok(None); }
        12|24 => (), // ask to close without new bytes
        13|14 => {
            w.write(EXTRA)?;
            let bad=&[0x30;257][..if case==13 {0} else {257}];
            assert_eq!(w.write(bad),Err(Error::Rejected(Status::Invalid as u32)));
            assert!(w.write(b"no").is_err());
        }
        15|23 => {
            let n=4096 - if case==15 {FIRST.len()} else {0};
            for data in pattern()[..n].chunks(256) { assert_eq!(w.write(data),Ok(data.len())); }
            assert_eq!(w.write(b"!"),Err(Error::Rejected(Status::TooSmall as u32)));
            assert!(w.write(b"no").is_err());
        }
        16 => { // One short prefix, then a chunk crossing the page limit.
            for data in pattern()[..4000].chunks(256) { assert_eq!(w.write(data),Ok(data.len())); }
            assert_eq!(w.write(&[0;100]),Err(Error::Rejected(Status::TooSmall as u32)));
            assert!(w.write(b"no").is_err());
        }
        _ => for data in io.sample.chunk.chunks(256) { assert_eq!(w.write(data),Ok(data.len())); },
    }
    if (25..=27).contains(&case) { io.pause(work); }
    io.state=State::Closed;
    w.finish(io,case!=10,io.sample.at,work)
}
fn main() {
    let args:Vec<_>=std::env::args().skip(1).collect();
    let b=match args[0].as_str() {"A"=>false,"B"=>true,_=>panic!()};
    let case:u32=args[1].parse().unwrap();
    let ids:Vec<u64>=args[2..].iter().map(|s|s.parse().unwrap()).collect();
    let mut io=Mock::open(b,Sample::new(case),&ids);
    let mut work=Box::new(Workspace::EMPTY);
    io.check_metadata(&mut work);
    if case==0 {
        println!("{} case=0 pid={} slot=Locked home=match reads={:?} writes={:?} sync={:?}",
            args[0],std::process::id(),io.reads,io.writes,io.flushes);
        assert_eq!((io.writes,io.flushes),([0;2],[0;2]));
        return;
    }
    let outcome=transaction(&mut io,&mut work);
    if matches!(outcome,Err(Error::Unconfirmed(_))) {
        assert!(io.files.iter().all(Image::current));
        io.state=State::Isolated;
        mark("isolated");
    }
    let s=&io.sample;
    let i=usize::from(b);
    let steps=[Step::RecoveryFlag,Step::OpenLog,Step::Records,Step::Commit,Step::Checkpoint,
        Step::CloseLog,Step::Retire,Step::Clean,Step::RecoveryFlag,Step::Verify];
    let ordered=if s.version==0 {[1,2,10,11,18,19,28,29]} else {[1,2,6,7,10,11,16,17]};
    let refused=|code:Status|Err(Error::Rejected(code as u32));
    let expected=match case {
        10|11=>Ok(None),
        4=>refused(Status::TooSmall),
        12..=16|23|24=>refused(Status::Invalid),
        17..=19=>refused(Status::NotPublic),
        20=>refused(Status::Unsupported),
        21|22=>refused(Status::Io),
        25..=27=>refused(Status::Identity),
        31..=60=>Err(Error::Unconfirmed(steps[s.fault as usize-1])),
        _=>Ok(Some(Receipt {sequence:if b {2+s.version} else {4+s.version},
            inode:home_pin(b).inode+1, bytes:s.expected.len() as u32,
            generation:(TEST_GEN+if s.version==0 {case} else {1}).try_into().unwrap()})),
    };
    println!("{} case={} pid={} {:?} phases={:?} reads={:?} writes={:?} sync={:?} cuts={:?} isolated={}",
        args[0],case,std::process::id(),outcome,io.calls,io.reads,io.writes,io.flushes,io.issued,
        io.state==State::Isolated);
    assert_eq!(outcome,expected);
    assert_eq!(io.faulted,s.fault>0||matches!(case,21|22));
    assert_eq!(io.writes[1-i],0);
    assert_eq!(io.flushes[1-i],0);
    assert_eq!(io.calls,match case {
        4|10..=17|21|23|24=>[1,0,0],18|20|22|25..=27=>[1,1,0],_=>[1,1,1],
    });
    let cuts=match outcome {
        Ok(None)|Err(Error::Rejected(_))=>0,
        Err(Error::Unconfirmed(_)) if s.fault==9=>0,
        Err(Error::Unconfirmed(_))=>s.fault.min(8),
        Ok(Some(_))=>8,
    };
    assert_eq!(io.flushes[i],cuts);
    assert_eq!(io.issued,ordered[..cuts as usize]);
    assert_eq!(io.writes[i],if s.fault==9 {1} else {io.issued.last().copied().unwrap_or(0)});
}
