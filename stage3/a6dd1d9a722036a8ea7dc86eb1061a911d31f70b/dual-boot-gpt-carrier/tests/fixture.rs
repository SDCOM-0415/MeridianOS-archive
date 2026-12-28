// Offline, inert test, no deployment, no receiver or credentials.
use uefi_image::{Carrier, Parameters};
use meridian_installed_root::Volume;
use meridian_root_probe::root_readback::Member;
use std::{fs::{File, OpenOptions, Permissions}, io::{Read, Seek, SeekFrom}, os::unix::fs::{OpenOptionsExt, PermissionsExt}};
const D: &str = "391a2b3c-2745-4162-8536-6a7b9c0def10";
const E: &str = "84b08f67-81fe-4e53-a829-39ae487c2de3";
const R: &str = "dee5084f-82f7-4e6c-89cb-e9448b14526f";
const F: &str = "619dcce2-330a-4110-9d98-7f342c00d731";
const H: &str = "93c5b324-9713-4940-a952-90a31e2b1122";
const J: &str = "c261420d-d4b4-479f-91a2-5b1aa0e65029";
fn id(s: &str) -> [u8;16] { crate::hex(s,true).unwrap() }
fn params(pair: bool, dual: bool) -> Parameters {
    let mut p = Parameters::parse(D.as_ref(), E.as_ref(), if pair { "393216" } else { "262144" }.as_ref(),
        "129024".as_ref(), &if pair { vec!["260096".into()] } else { vec![] }).unwrap();
    p.dual=dual;
    p
}
pub fn run() {
    let pe=include_bytes!(env!("PUBLIC_EFI"));
    let mut input=File::open(std::env::args_os().nth(1).unwrap()).unwrap();
    assert!(input.metadata().unwrap().is_file());
    assert_eq!(input.metadata().unwrap().len(),201326592);
    input.seek(SeekFrom::Start(129024*512)).unwrap();
    let (mut root,mut home)=(vec![0;64<<20],vec![0;64<<20]);
    input.read_exact(&mut root).unwrap();
    input.read_exact(&mut home).unwrap();
    let entries=[
        Member{path:"/",mode:0o755,body:None},
        Member{path:"/sample.txt",mode:0o644,body:Some(b"Meridian inert ROOT text only.\n")},
        Member{path:"/root",mode:0o700,body:None},
        Member{path:"/home",mode:0o755,body:None},
    ];
    for pair in [false, true] {
        let r=Volume{partuuid:id(R),fs_uuid:id(F)};
        let h=pair.then(||Volume{partuuid:id(H),fs_uuid:id(J)});
        let other=pair.then_some(home.as_slice());
        let name=if pair {"B.raw"} else {"A.raw"};
        let carrier=Carrier::new(params(pair,true),r,h,pe).unwrap();
        assert!(carrier.dual());
        assert_eq!(carrier.home_uuid(),h.map(|x| x.fs_uuid));
        let mut out=OpenOptions::new().write(true).create_new(true).mode(0o600).open(name).unwrap();
        carrier.write(&mut out,&root,other).unwrap();
        out.set_permissions(Permissions::from_mode(0o400)).unwrap();
        out.sync_all().unwrap();
        drop(out);
        let mut seen=File::open(name).unwrap();
        carrier.readback(&mut seen,&root,other,&entries).unwrap();
        assert_eq!(seen.metadata().unwrap().len(),carrier.bytes() as u64);
        assert_eq!(seen.metadata().unwrap().permissions().mode() & 0o7777,0o400);
        println!("PASS dual {name} {} bytes: carrier.write, carrier.readback, GPT+FAT+ext4, BIOS copies/CRC",carrier.bytes());
    }
}
