// Test only: return a complete inert volume, not a system manifest.
use super::*;
use super::super::{D,E,F,R,H,J,id,params};
use meridian_gpt_probe::gpt_readback as gpt;
const PE: &[u8] = include_bytes!(env!("PUBLIC_EFI"));
fn rows() -> [Member<'static>;4] {[
    Member{path:"/",mode:0o755,body:None},
    Member{path:"/sample.txt",mode:0o644,body:Some(b"Meridian inert ROOT text only.\n")},
    Member{path:"/root",mode:0o700,body:None},
    Member{path:"/home",mode:0o755,body:None},
]}
fn disk(pair: bool, dual: bool) -> Carrier<'static> {
    Carrier::new(params(pair,dual),
        Volume{partuuid:id(R), fs_uuid:id(F)},
        pair.then(||Volume{partuuid:id(H), fs_uuid:id(J)}),PE).unwrap()
}
#[test]
fn publish() {
    let pair=std::env::var("PAIR").unwrap()=="B";
    let dual=std::env::var("DUAL").unwrap()=="1";
    let name=if dual {"dual.raw"} else {"uefi.raw"};
    let c=disk(pair,dual);
    materialize(id(F),&rows(),Some(&c)).unwrap();
    check_file(name,&fs::symlink_metadata(name).unwrap(),0o400,c.bytes()).unwrap();
    assert!(absent(STAGE).is_ok() && absent(FINAL).is_ok());
    assert_eq!(fs::read_dir(".").unwrap().count(),1);
    let mut raw=fs::read(name).unwrap();
    let probe=|bytes:&[u8]| gpt::extent(bytes,id(D),id(E),id(R),pair.then(||id(H)),PE);
    let expected=(4131,PE.len()/512);
    assert_eq!(probe(&raw),Some(expected));
    let legacy=|bytes:&[u8]| super::super::boot_check(bytes,PE,expected);
    assert_eq!(legacy(&raw),dual);
    assert!(materialize(id(F),&rows(),Some(&c)).is_err());
    assert!(absent(STAGE).is_ok() && fs::read(name).unwrap()==raw);
    if !dual {
        assert_eq!(raw[..440],[0;440]);
        assert!(raw[34*512..2048*512].iter().all(|x|*x==0));
        assert!(materialize(id(F),&rows(),Some(&disk(pair,true))).is_err());
        assert!(absent(STAGE).is_ok() && absent("dual.raw").is_ok());
        println!("UEFI old: zero prefix, rejects overwrite or stale UEFI-to-dual, no staging");
        return;
    }
    // Pure RAM, never edit the output file or execute changed contents.
    let end=raw.len();
    let stage=64*512;
    let fault=[0,419,420,424,431,432,439,34*512,35*512,64*512-1,stage,stage+511,
        96*512-5,96*512-1,96*512,128*512,160*512,2048*512-1,4131*512,4131*512+PE.len()-1];
    for at in fault {
        raw[at]^=1;
        assert!(!legacy(&raw),"boot fault missed at {at}");
        raw[at]^=1;
    }
    let gpt_fat=[446,450,454,458,462,510,512,1024+32,1024+40,1024+128+16,
        end-33*512,end-512+16,2048*512+13,2048*512+14,2048*512+36,
        (2048+6)*512+12,(2048+32)*512+5*4,(2048+1056)*512+5*4,
        4128*512+26,4129*512+64+26,4130*512+64+26,4130*512+64+28,
        4131*512,4131*512+PE.len()-1];
    for at in gpt_fat {
        raw[at]^=1;
        assert!(probe(&raw).is_none(),"GPT/FAT fault missed at {at}");
        raw[at]^=1;
    }
    assert!(probe(&raw[..end-1]).is_none());
    assert!(!legacy(&raw[..2048*512-1]));
    // Corrupt both FAT mirrors consistently. Redundant but wrong must fail.
    for at in [5,5+expected.1-1] {
        for fat in [32,1056] {raw[(2048+fat)*512+at*4]^=1;}
        assert!(probe(&raw).is_none());
        for fat in [32,1056] {raw[(2048+fat)*512+at*4]^=1;}
    }
    assert_eq!(probe(&raw),Some(expected));
    assert!(legacy(&raw));
    println!("dual: 20 boot + 24 GPT/FAT + 2 truncations + 2 mirror-consistent corruption checks; overwrite rejected");
}
#[test]
fn stale() {
    let c=disk(false,true);
    for path in [FINAL,DISK,"dual.raw",STAGE] {
        fs::write(path,b"inert").unwrap();
        assert!(materialize(id(F),&rows(),Some(&c)).is_err());
        assert_eq!(fs::read(path).unwrap(),b"inert");
        assert_eq!(fs::read_dir(".").unwrap().count(),1);
        fs::remove_file(path).unwrap();
    }
    let h=Volume{partuuid:id(H),fs_uuid:id(J)};
    let r=Volume{partuuid:id(R),fs_uuid:id(F)};
    assert!(Carrier::new(params(true,true),r,None,PE).is_err());
    assert!(Carrier::new(params(false,true),r,Some(h),PE).is_err());
    assert!(Carrier::new(params(true,true),r,Some(r),PE).is_err());
    let mut bad=rows();
    bad[3].mode=0o700;
    assert!(materialize(id(F),&bad,Some(&disk(true,true))).is_err());
    assert_eq!(fs::read_dir(".").unwrap().count(),0);
    println!("stale outputs/staging 4 + A/B mix 2 + repeated identity 1 + bad HOME mode 1 rejected");
}
