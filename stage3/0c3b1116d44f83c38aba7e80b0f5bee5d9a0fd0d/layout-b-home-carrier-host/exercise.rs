// Copied into the temporary host test module, never the production source.
// No receipt, plan, deployment, sealed package or executable payload.
use super::*;
use super::super::{baseline, image_option};
use std::{ffi::OsString, io::{Seek,SeekFrom}, sync::atomic::{AtomicU8,Ordering}};
pub(super) static FAULT: AtomicU8 = AtomicU8::new(0);
const D: &str = "391a2b3c-2745-4162-8536-6a7b9c0def10";
const E: &str = "84b08f67-81fe-4e53-a829-39ae487c2de3";
const R: &str = "dee5084f-82f7-4e6c-89cb-e9448b14526f";
const F: &str = "619dcce2-330a-4110-9d98-7f342c00d731";
const H: &str = "93c5b324-9713-4940-a952-90a31e2b1122";
const J: &str = "c261420d-d4b4-479f-91a2-5b1aa0e65029";
const OTHER: &str = "33e8f057-4283-45db-a36e-83451fce019e";
const DAT: &[u8] = b"Meridian inert ROOT text only.\n";
fn id(s:&str) -> [u8;16] {crate::hex(s,true).unwrap()}
fn volume() -> Volume { Volume{partuuid:id(R),fs_uuid:id(F)} }
fn separate() -> Volume { Volume{partuuid:id(H),fs_uuid:id(J)} }
fn empty() {assert!(fs::read_dir(".").unwrap().next().is_none());}
fn args(a:&[&str])->Vec<OsString>{a.iter().map(OsString::from).collect()}
fn cli(d:&str,e:&str,pair:bool) -> Vec<OsString> {
    let mut a=args(&["verify-system","COUNT","HASH","--uefi-image",d,e]);
    if pair {a.extend(args(&["393216","129024","260096"]));}
    else {a.extend(args(&["262144","129024"]));}
    a
}
fn params(d:&str,e:&str,pair:bool) -> Parameters {
    let a=cli(d,e,pair);
    let (rest,choice)=image_option(&a).unwrap();
    assert_eq!(rest,&a[..3]);
    let choice=choice.unwrap();
    assert!(choice.pe.is_empty());
    choice.disk.unwrap()
}
fn directory(name:&str) {
    fs::DirBuilder::new().mode(0o700).create(name).unwrap();
    std::env::set_current_dir(name).unwrap();
}
fn done() {std::env::set_current_dir("..").unwrap();}
pub(super) fn short(file:&mut File) -> io::Result<()> {
    file.seek(SeekFrom::Start(1))?;
    Ok(())
}
pub(super) fn marker(path:&str) -> io::Result<()> {
    OpenOptions::new().create_new(true).write(true).mode(0o600).open(path)?.write_all(b"preserve")
}
fn rejected(a:&[OsString]) {assert!(!matches!(image_option(a),Ok((_,Some(_)))),"{a:?}");}
fn parameters(text:&[u8]) {
    let a=args(&["verify-system","COUNT","HASH","--root-image"]);
    assert!(image_option(&a).unwrap().1.unwrap().disk.is_none());
    assert!(image_option(&a[..3]).unwrap().1.is_none());
    for pair in [false,true] {
        let args=cli(D,E,pair);
        let mut count=0;
        for i in 0..args.len() {
            let mut x=args.clone();
            x.remove(i);
            rejected(&x);
            count+=1;
        }
        for (i,name) in [(0,"verify"),(3,"--root-image"),(3,"--target-layout")] {
            let mut x=args.clone();
            x[i]=OsString::from(name);
            rejected(&x);
            count+=1;
        }
        for extra in ["extra","260096","--target-layout","--root-image"] {
            let mut x=args.clone();
            x.push(OsString::from(extra));
            rejected(&x);
            count+=1;
        }
        for (i,data) in [(4,""),(5,"0"),(4,"391A2B3C-2745-4162-8536-6A7B9C0DEF10"),
            (4,"391a2b3c2745416285366a7b9c0def10"),(5," 84b08f67-81fe-4e53-a829-39ae487c2de3"),
            (6,"0262144"),(6,"262145"),(6,"262143"),(6,"18446744073709551616"),(6,"4295229440"),
            (6,"393215"),(6,"393217"),(6,"391168"),(6,"391201"),(6,"0393216"),
            (6,if pair {"262144"} else {"393216"}),
            (7,"0"),(7,"129023"),(7,"129025"),(7,"131039"),(7,"131040"),(7,"133120"),
            (7,"-129024"),(7,"+129024"),(7,"129024 "), (7,"4295096320"),
            (8,"0"),(8,"260095"),(8,"260097"),(8,"+260096"),(8,"-260096"),(8,"0260096"),
            (8,"260096 "),(8,"4295227392"),(8,"262111"),(8,"391168"),(8,"18446744073709551616")] {
            if i>=args.len() {continue;}
            let mut x=args.clone();
            x[i]=OsString::from(data);
            rejected(&x);
            count+=1;
        }
        let base=[D,E,R,F,H,J];
        let mut bad_ids=0;
        for i in 0..if pair {6} else {4} {
            for alt in ["00000000-0000-0000-0000-000000000000","ffffffff-ffff-ffff-ffff-ffffffffffff",
                        "c12a7328-f81f-11d2-ba4b-00a0c93ec93b","0fc63daf-8483-4772-8e79-3d69d8477de4"]
                        .into_iter().chain(base[..i].iter().copied()) {
                let mut ids=base;
                ids[i]=alt;
                let p=params(ids[0],ids[1],pair);
                let root=Volume{partuuid:id(ids[2]),fs_uuid:id(ids[3])};
                let home=pair.then(||Volume{partuuid:id(ids[4]),fs_uuid:id(ids[5])});
                assert!(Carrier::new(p,root,home,text).is_err());
                bad_ids+=1;
            }
        }
        assert!(Carrier::new(params(D,E,pair),volume(),(!pair).then(separate),text).is_err());
        for n in [0,511,512,513,1048576,33554432,33554433] {
            let data=vec![b'q';n];
            assert_eq!(Carrier::new(params(D,E,pair),volume(),pair.then(separate),&data).is_ok(),
                       (512..=33554432).contains(&n));
        }
        println!("separate={pair}: args rejected/nonmatch={count} IDs rejected={bad_ids} layout mismatch=1 payload bounds=7");
    }
    empty();
}
fn same_a(text:&[u8], entries:&[Member<'_>]) {
    let raw=fs::read("disk/uefi.raw").unwrap();
    assert_eq!(raw.len(),134217728);
    let root=&raw[129024*512..260096*512];
    let ids=baseline::Parameters::parse(D.as_ref(),E.as_ref(),"262144".as_ref(),"129024".as_ref()).unwrap();
    let old=baseline::Carrier::new(ids,volume(),text).unwrap();
    let name="reference.raw";
    let mut f=OpenOptions::new().create_new(true).write(true).mode(0o600).open(name).unwrap();
    old.write(&mut f,root).unwrap();
    f.set_permissions(Permissions::from_mode(0o400)).unwrap();
    f.sync_all().unwrap();
    drop(f);
    old.readback(&mut File::open(name).unwrap(),root,entries).unwrap();
    assert!(fs::read(name).unwrap()==raw);
    fs::remove_file(name).unwrap();
    println!("layout A byte-identical to old writer with the same checked input, 134217728 bytes");
}
fn checked(bytes:&[u8],pe:&[u8],r:&str,h:Option<&str>) -> bool {
    meridian_gpt_probe::gpt_readback::matches(bytes,id(D),id(E),id(r),h.map(id),pe)
}
fn b_checks(b:&Carrier<'_>, a:&Carrier<'_>, text:&[u8], entries:&[Member<'_>]) {
    let raw=fs::read("paired/uefi.raw").unwrap();
    assert_eq!(raw.len(),201326592);
    let root=&raw[129024*512..260096*512];
    let home=&raw[260096*512..391168*512];
    assert!(checked(&raw,text,R,Some(H)));
    assert!(!checked(&raw,text,R,None));
    assert!(!checked(&raw,text,R,Some(E)));
    assert!(!checked(&raw,text,R,Some(OTHER)));
    assert!(!checked(&raw,text,OTHER,Some(H)));
    assert!(!checked(&raw,text,H,Some(R)));
    assert!(!checked(&raw[..raw.len()-1],text,R,Some(H)));
    assert!(!checked(&raw,&text[..text.len()-1],R,Some(H)));
    assert!(root_readback::matches(root,id(F),entries));
    assert!(root_readback::empty_home(home,id(J)));
    assert!(!root_readback::matches(root,id(J),entries));
    assert!(!root_readback::empty_home(home,id(F)));
    assert!(!root_readback::empty_home(root,id(F)));
    assert!(!root_readback::matches(home,id(J),entries));
    assert!(!root_readback::empty_home(&home[..home.len()-1],id(J)));
    let path="absent-or-extra";
    let mut f=OpenOptions::new().create_new(true).write(true).mode(0o600).open(path).unwrap();
    assert!(b.write(&mut f,root,None).is_err());
    assert!(b.write(&mut f,root,Some(&home[..home.len()-1])).is_err());
    assert!(b.write(&mut f,&root[..root.len()-1],Some(home)).is_err());
    assert!(a.write(&mut f,root,Some(home)).is_err());
    assert!(a.write(&mut f,root,Some(&[])).is_err());
    assert_eq!(f.metadata().unwrap().len(),0);
    drop(f);
    fs::remove_file(path).unwrap();
    println!("B readback: 7 GPT/FAT, 5 filesystem and 5 volume shape rejections");
}
#[test]
fn carrier() {
    let text=b"Ordinary text. No EFI loader.\n".repeat(23);
    let entries=[
        Member{path:"/",mode:0o755,body:None},
        Member{path:"/sample.txt",mode:0o644,body:Some(DAT)},
        Member{path:"/root",mode:0o700,body:None},
        Member{path:"/home",mode:0o755,body:None},
    ];
    parameters(&text);
    let a=Carrier::new(params(D,E,false),volume(),None,&text).unwrap();
    let b=Carrier::new(params(D,E,true),volume(),Some(separate()),&text).unwrap();
    assert_eq!(a.bytes(),134217728);
    assert_eq!(b.bytes(),201326592);
    assert!(materialize(id(F),&entries[..3],Some(&b)).is_err());
    let nonempty=[Member{path:"/",mode:0o755,body:None},Member{path:"/home",mode:0o755,body:None},
                  Member{path:"/home/block",mode:0o755,body:None}];
    assert!(materialize(id(F),&nonempty,Some(&b)).is_err());
    empty();
    directory("existing");
    marker(DISK).unwrap();
    assert!(materialize(id(F),&entries,Some(&b)).is_err());
    assert_eq!(fs::read(DISK).unwrap(),b"preserve");
    absent(STAGE).unwrap();
    done();
    directory("existing-stage");
    fs::create_dir(STAGE).unwrap();
    marker(&format!("{STAGE}/unrelated")).unwrap();
    assert!(materialize(id(F),&entries,Some(&b)).is_err());
    assert_eq!(fs::read(format!("{STAGE}/unrelated")).unwrap(),b"preserve");
    absent(DISK).unwrap();
    done();
    directory("different-volume");
    let other=Carrier::new(params(D,E,true),Volume{partuuid:id(R),fs_uuid:id(OTHER)},Some(separate()),&text).unwrap();
    let err=materialize(id(F),&entries,Some(&other)).unwrap_err();
    assert!(err.to_string().contains("carrier readback mismatch"),"{err}");
    empty();
    done();
    for (i,name) in [(1,"late-conflict"),(2,"short-read"),(3,"directory-sync"),(4,"cleanup"),
                     (5,"hidden-root-not-empty"),(6,"home-not-empty"),(7,"different-home-id")] {
        directory(name);
        FAULT.store(i,Ordering::Relaxed);
        let error=materialize(id(F),&entries,Some(&b)).unwrap_err();
        FAULT.store(0,Ordering::Relaxed);
        println!("{name} expected: {error}");
        match i {
            1 => { assert_eq!(error.kind(),io::ErrorKind::AlreadyExists);
                   assert_eq!(fs::read(DISK).unwrap(),b"preserve"); absent(STAGE).unwrap(); }
            2 => { assert_eq!(error.kind(),io::ErrorKind::UnexpectedEof); empty(); }
            3 => { assert!(error.to_string().contains("test-only")); empty(); }
            4 => { assert_eq!(fs::read(format!("{STAGE}/unrelated")).unwrap(),b"preserve");
                   absent(DISK).unwrap(); assert!(fs::symlink_metadata(STAGE).unwrap().is_dir()); }
            5..=7 => {assert!(error.to_string().contains("does not match its expected contents")); empty();}
            _ => unreachable!(),
        }
        for path in [RAW,TEMP,HOME,FINAL] {absent(path).unwrap();}
        done();
    }
    for (name,image,choice,len) in [
        ("root",FINAL,None,IMAGE_BYTES),("disk",DISK,Some(&a),134217728),
        ("paired",DISK,Some(&b),201326592)] {
        directory(name);
        materialize(id(F),&entries,choice).unwrap();
        let meta=fs::symlink_metadata(image).unwrap();
        check_file(image,&meta,0o400,len).unwrap();
        absent(STAGE).unwrap();
        assert_eq!(fs::read_dir(".").unwrap().count(),1);
        assert!(materialize(id(F),&entries,choice).is_err());
        check_file(image,&meta,0o400,len).unwrap();
        assert_eq!(fs::read_dir(".").unwrap().count(),1);
        done();
    }
    same_a(&text,&entries);
    b_checks(&b,&a,&text,&entries);
    directory("largest");
    let data=vec![b't';33554432];
    let max=Carrier::new(params(D,E,true),volume(),Some(separate()),&data).unwrap();
    materialize(id(F),&entries,Some(&max)).unwrap();
    check_file(DISK,&fs::symlink_metadata(DISK).unwrap(),0o400,201326592).unwrap();
    absent(STAGE).unwrap();
    assert_eq!(fs::read_dir(".").unwrap().count(),1);
    done();
    println!("12 expected preflight or staging failures; ROOT/A/B single-output and no-overwrite; maximum B payload 33554432");
}

// Private call of the fixed-layout file publisher only. Every byte is
// non-executable text. Tildes are deliberately NOT a deployment manifest;
// no plan, record, program, credential or approval path is exercised.
#[test]
fn fixed_names_only() {
    directory("fixed");
    let n=if cfg!(os_installed_command) {9usize} else {8usize};
    let files:Vec<Vec<u8>>=(0..n).map(|i|format!("inert text {i}\n").into_bytes()).collect();
    let filler=[b'~';SIZE];
    let text=b"Ordinary text. No EFI loader.\n".repeat(23);
    let carrier=|pair| Some((params(D,E,pair),text.as_slice()));
    assert!(publish(volume(),Some(separate()),&files,&filler,None).is_err());
    assert!(publish(volume(),Some(separate()),&files,&filler,carrier(false)).is_err());
    assert!(publish(volume(),None,&files,&filler,carrier(true)).is_err());
    assert!(publish(volume(),Some(separate()),&files[..n-1],&filler,carrier(true)).is_err());
    let mut extra=files.clone();
    extra.push(b"Inert surplus".to_vec());
    assert!(publish(volume(),Some(separate()),&extra,&filler,carrier(true)).is_err());
    empty();
    marker(FINAL).unwrap();
    publish(volume(),Some(separate()),&files,&filler,carrier(true)).unwrap();
    check_file(DISK,&fs::symlink_metadata(DISK).unwrap(),0o400,201326592).unwrap();
    assert_eq!(fs::read(FINAL).unwrap(),b"preserve");
    absent(STAGE).unwrap();
    assert_eq!(fs::read_dir(".").unwrap().count(),2);
    assert!(publish(volume(),Some(separate()),&files,&filler,carrier(true)).is_err());
    assert_eq!(fs::read(FINAL).unwrap(),b"preserve");
    println!("fixed names: {} ROOT members; HOME empty; 5 input rejections; existing standalone file unchanged",11+n);
    done();
}
