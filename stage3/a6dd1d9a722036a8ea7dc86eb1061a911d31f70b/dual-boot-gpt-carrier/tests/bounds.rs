use super::*;
#[test]
fn bounds() {
    let pe:&[u8]=include_bytes!(env!("PUBLIC_EFI"));
    let extent=(4131,pe.len()/512);
    assert!(check(MBR,STAGE,pe,extent).is_some());
    let base:&[u8]=include_bytes!(env!("ZERO_BASE"));
    let unsealed:&[u8]=include_bytes!(concat!(env!("MERIDIAN_GPT_BOOT"),"/zero/stage2.bin"));
    assert!(check(MBR,unsealed,base,(4131,base.len()/512)).is_some());
    assert!(check(MBR,STAGE,base,(4131,base.len()/512)).is_none());
    assert!(check(MBR,unsealed,pe,extent).is_none());
    let foot=STAGE.len()-20;
    let off=word(STAGE,foot);
    let count=word(STAGE,foot+2);
    let a=word(STAGE,foot+4);
    let b=word(STAGE,foot+6);
    for at in (off..off+16).chain(count..count+2).chain(a..b) {
        let mut trial=*STAGE;
        trial[at]^=1;
        assert!(check(MBR,&trial,pe,extent).is_none());
    }
    for at in 424..440 {
        let mut trial=*MBR;
        trial[at]^=1;
        assert!(check(&trial,STAGE,pe,extent).is_none());
    }
    for x in [(0,extent.1),(4130,extent.1),(4132,extent.1),(129024,extent.1),
        (usize::MAX,extent.1),(4131,0),(4131,extent.1-1),(4131,extent.1+1),(4131,usize::MAX)] {
        assert!(check(MBR,STAGE,pe,x).is_none());
    }
    for len in [0,1,511,512,pe.len()-1,pe.len()+1,LIMIT+1] {
        let mut value=pe.to_vec();
        value.resize(len,0);
        assert!(check(MBR,STAGE,&value,(4131,len.div_ceil(512))).is_none());
    }
    let nt=dword(pe,60) as usize;
    let kind=[0,60,nt,nt+4,nt+6,nt+20,nt+24,nt+48,nt+52,nt+80,nt+84,nt+264+12,nt+264+16,nt+264+20];
    for at in kind {
        let mut trial=pe.to_vec();
        trial[at]^=1;
        assert!(check(MBR,STAGE,&trial,extent).is_none(),"PE field {at}");
    }
    println!("zero slot shape only + public PE; 2 wrong pairs, {} EDD/copy bytes, 9 lengths/locations, 7 byte counts, {} PE fields rejected",b-a+34,kind.len());
}
