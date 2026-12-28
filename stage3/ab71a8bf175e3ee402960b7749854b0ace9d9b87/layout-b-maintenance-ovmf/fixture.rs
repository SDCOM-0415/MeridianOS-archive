// Host-only Layout B fixture. No deployment inputs or authority.
use super::*;
const D: &str = "391a2b3c-2745-4162-8536-6a7b9c0def10";
const E: &str = "84b08f67-81fe-4e53-a829-39ae487c2de3";
const R: &str = "dee5084f-82f7-4e6c-89cb-e9448b14526f";
const F: &str = "619dcce2-330a-4110-9d98-7f342c00d731";
const H: &str = "93c5b324-9713-4940-a952-90a31e2b1122";
const J: &str = "c261420d-d4b4-479f-91a2-5b1aa0e65029";
const DAT: &[u8] = b"Meridian inert ROOT text only.\n";
fn id(s:&str) -> [u8;16] {crate::hex(s,true).unwrap()}
fn volume() -> Volume { Volume{partuuid:id(R),fs_uuid:id(F)} }
fn separate() -> Volume { Volume{partuuid:id(H),fs_uuid:id(J)} }

#[test]
fn maintenance_check() {
    let pe=include_bytes!("maintenance.efi");
    assert_eq!(&pe[..2],b"MZ");
    let entries=[
        Member{path:"/",mode:0o755,body:None},
        Member{path:"/sample.txt",mode:0o644,body:Some(DAT)},
        Member{path:"/root",mode:0o700,body:None},
        Member{path:"/home",mode:0o755,body:None},
    ];
    let p=Parameters::parse(D.as_ref(),E.as_ref(),"393216".as_ref(),
        "129024".as_ref(),&["260096".into()]).unwrap();
    let disk=Carrier::new(p,volume(),Some(separate()),pe).unwrap();
    assert_eq!(disk.bytes(),201326592);
    materialize(id(F),&entries,Some(&disk)).unwrap();
    check_file(DISK,&fs::symlink_metadata(DISK).unwrap(),0o400,disk.bytes()).unwrap();
    assert!(absent(STAGE).is_ok() && absent(FINAL).is_ok());
    assert_eq!(fs::read_dir(".").unwrap().count(),1);
}
