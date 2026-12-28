// Nested in the private test copy only. No plan/receipt is constructed.
// Call the ordinary file producer below the separately checked CLI, with
// the same inert text in the EFI carrier and a synthetic minimal root.
use super::*;
use meridian_installed_root::Volume;
use std::{ffi::OsString, io::{Seek,SeekFrom}, sync::atomic::{AtomicU8,Ordering}};
use super::super::{image_option, uefi_image::Parameters};
pub(super) static FAULT: AtomicU8 = AtomicU8::new(0);
const D: &str = "391a2b3c-2745-4162-8536-6a7b9c0def10";
const E: &str = "84b08f67-81fe-4e53-a829-39ae487c2de3";
const R: &str = "dee5084f-82f7-4e6c-89cb-e9448b14526f";
const F: &str = "619dcce2-330a-4110-9d98-7f342c00d731";
const OTHER: &str = "33e8f057-4283-45db-a36e-83451fce019e";
const DAT: &[u8] = b"Meridian inert ROOT text only.\n";
fn id(s:&str) -> [u8;16] {crate::hex(s,true).unwrap()}
fn params() -> Parameters {
    Parameters::parse(D.as_ref(),E.as_ref(),"262144".as_ref(),"129024".as_ref()).unwrap()
}
fn volume() -> Volume { Volume{partuuid:id(R),fs_uuid:id(F)} }
fn empty() {assert!(fs::read_dir(".").unwrap().next().is_none());}
fn args(a:&[&str])->Vec<OsString>{a.iter().map(OsString::from).collect()}
fn directory(name:&str) {
    fs::DirBuilder::new().mode(0o700).create(name).unwrap();
    std::env::set_current_dir(name).unwrap();
}
fn done() {std::env::set_current_dir("..").unwrap();}
pub(super) fn short(file:&mut File) -> io::Result<()> {
    file.seek(SeekFrom::Start(1))?;
    Ok(())
}
#[test]
fn carrier() {
    let text = b"Ordinary text. No EFI loader.\n".repeat(23);
    let entries = [
        Member{path:"/",mode:0o755,body:None},
        Member{path:"/sample.txt",mode:0o644,body:Some(DAT)},
        Member{path:"/root",mode:0o700,body:None},
        Member{path:"/home",mode:0o755,body:None},
    ];
    let disk=Carrier::new(params(),volume(),&text).unwrap();
    let a=args(&["verify-system","COUNT","HASH","--uefi-image",D,E,"262144","129024"]);
    let (rest,choice)=image_option(&a).unwrap();
    assert_eq!(rest,&a[..3]);
    let choice=choice.unwrap();
    assert!(choice.pe.is_empty() && choice.disk.is_some());
    let b=args(&["verify-system","COUNT","HASH","--root-image"]);
    assert!(image_option(&b).unwrap().1.unwrap().disk.is_none());
    assert!(image_option(&a[..3]).unwrap().1.is_none());
    let mut count=0;
    for i in 0..8 {
        let mut x=a.clone();
        x.remove(i);
        assert!(image_option(&x).unwrap().1.is_none());
        count+=1;
    }
    for (i,name) in [(0,"verify"),(3,"--root-image"),(3,"--target-layout")] {
        let mut x=a.clone();
        x[i]=OsString::from(name);
        assert!(image_option(&x).unwrap().1.is_none());
        count+=1;
    }
    let mut x=a.clone();
    x.push(OsString::from("extra"));
    assert!(image_option(&x).unwrap().1.is_none());
    count+=1;
    for (i,data) in [(4,""),(5,"0"),(4,"391A2B3C-2745-4162-8536-6A7B9C0DEF10"),
        (4,"391a2b3c2745416285366a7b9c0def10"),(5," 84b08f67-81fe-4e53-a829-39ae487c2de3"),
        (6,"0262144"),(6,"262145"),(6,"262143"),(6,"18446744073709551616"),(6,"4295229440"),
        (7,"0"),(7,"129023"),(7,"129025"),(7,"131039"),(7,"131040"),(7,"133120"),
        (7,"-129024"),(7,"+129024"),(7,"129024 "), (7,"4295096320")] {
        let mut x=a.clone();
        x[i]=OsString::from(data);
        assert!(image_option(&x).is_err());
        count+=1;
    }
    for i in 0..4 {
        let base=[D,E,R,F];
        for alt in ["00000000-0000-0000-0000-000000000000","ffffffff-ffff-ffff-ffff-ffffffffffff",
                    "c12a7328-f81f-11d2-ba4b-00a0c93ec93b","0fc63daf-8483-4772-8e79-3d69d8477de4"]
                    .into_iter().chain(base[..i].iter().copied()) {
            let mut ids=base;
            ids[i]=alt;
            let p=Parameters::parse(ids[0].as_ref(),ids[1].as_ref(),"262144".as_ref(),"129024".as_ref()).unwrap();
            let r=Volume {partuuid:id(ids[2]),fs_uuid:id(ids[3])};
            assert!(Carrier::new(p,r,&text).is_err());
            count+=1;
        }
    }
    for n in [0,511,512,513,1048576,33554432,33554433] {
        let data=vec![b'q';n];
        assert_eq!(Carrier::new(params(),volume(),&data).is_ok(),(512..=33554432).contains(&n));
    }
    empty();
    println!("arguments and identities: {count} rejected/nonmatches; payload bounds: 7");
    directory("existing");
    fs::write(DISK,b"preserve").unwrap();
    assert!(materialize(id(F),&entries,Some(&disk)).is_err());
    assert_eq!(fs::read(DISK).unwrap(),b"preserve");
    absent(STAGE).unwrap();
    done();
    directory("existing-stage");
    fs::create_dir(STAGE).unwrap();
    fs::write(format!("{STAGE}/unrelated"),b"preserve").unwrap();
    assert!(materialize(id(F),&entries,Some(&disk)).is_err());
    assert_eq!(fs::read(format!("{STAGE}/unrelated")).unwrap(),b"preserve");
    absent(DISK).unwrap();
    done();
    directory("different-volume");
    let other=Carrier::new(params(),Volume{partuuid:id(R),fs_uuid:id(OTHER)},&text).unwrap();
    let err=materialize(id(F),&entries,Some(&other)).unwrap_err();
    assert!(err.to_string().contains("carrier readback mismatch"),"{err}");
    empty();
    done();
    directory("first-readback");
    let wrong=[Member{path:"/",mode:0o700,body:None}];
    assert!(materialize(id(F),&wrong,Some(&disk)).is_err());
    empty();
    done();
    for (i,name) in [(1,"late-conflict"),(2,"short-read"),(3,"directory-sync"),(4,"cleanup")] {
        directory(name);
        FAULT.store(i,Ordering::Relaxed);
        let error=materialize(id(F),&entries,Some(&disk)).unwrap_err();
        FAULT.store(0,Ordering::Relaxed);
        println!("{name} expected: {error}");
        match i {
            1 => { assert_eq!(error.kind(),io::ErrorKind::AlreadyExists);
                   assert_eq!(fs::read(DISK).unwrap(),b"preserve"); absent(STAGE).unwrap(); }
            2 => { assert_eq!(error.kind(),io::ErrorKind::UnexpectedEof); empty(); }
            3 => { assert!(error.to_string().contains("test-only")); empty(); }
            4 => { assert_eq!(fs::read(format!("{STAGE}/unrelated")).unwrap(),b"preserve");
                   absent(DISK).unwrap(); absent(RAW).unwrap(); absent(TEMP).unwrap(); }
            _ => unreachable!(),
        }
        absent(FINAL).unwrap();
        done();
    }
    for (name,image,choice,len) in [
        ("root",FINAL,None,IMAGE_BYTES),
        ("disk",DISK,Some(&disk),uefi_image::BYTES)] {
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
    directory("largest");
    let data=vec![b't';33554432];
    let max=Carrier::new(params(),volume(),&data).unwrap();
    materialize(id(F),&entries,Some(&max)).unwrap();
    check_file(DISK,&fs::symlink_metadata(DISK).unwrap(),0o400,uefi_image::BYTES).unwrap();
    absent(STAGE).unwrap();
    assert_eq!(fs::read_dir(".").unwrap().count(),1);
    done();
    println!("8 staging failures; two independent no-replace publications; no extra output");
    println!("maximum text: 33554432 bytes, 65536 payload clusters");
}
