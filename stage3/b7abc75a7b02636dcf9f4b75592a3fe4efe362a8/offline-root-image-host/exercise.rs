// Synthetic member and filesystem checks only. No sealed PE, deployment
// credentials, plan, system manifests, package or real native program.
use super::*;
use std::sync::atomic::{AtomicU8, Ordering};
pub(super) static FAULT: AtomicU8 = AtomicU8::new(0);
const ID: [u8;16] = [0x8d,0x57,0x1e,0x86,0x58,0x17,0x4b,0xfa,0x96,0x00,0x15,0x10,0xb3,0xa5,0x9b,0x14];

fn plain(files: &[Vec<u8>]) -> Vec<Member<'_>> {
    let mut rows = Vec::new();
    for path in ["/", "/bin", "/etc", "/etc/meridian", "/sbin",
                 "/usr", "/usr/share", "/usr/share/meridian", "/root", "/home"] {
        rows.push(Member {path,mode:if path=="/root" {0o700} else {0o755},body:None});
    }
    for (i,(body,path)) in files.iter().zip([
        "/bin/a.txt", "/etc/meridian/b.txt","/sbin/c.txt","/sbin/d.txt","/sbin/e.txt","/sbin/f.txt",
        "/usr/share/meridian/g.txt", "/usr/share/meridian/h.txt", "/usr/share/meridian/i.txt",
        "/bin/j.txt"]).enumerate() {
        rows.push(Member{path,mode:match i {1=>0o644,6..=8=>0o444,_=>0o555},body:Some(body)});
    }
    rows
}

#[test]
fn ordinary() -> io::Result<()> {
    let mut child = checksum()?;
    child.stdin.take().unwrap().write_all(b"abc")?;
    let hash = child.wait_with_output()?;
    assert!(hash.status.success());
    assert_eq!(hash.stdout, b"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad  -\n");
    let mut files:Vec<Vec<u8>> = [65536usize,1024,65535,4096,4097,1,11358,38130,1680,8192]
        .into_iter().enumerate().map(|(i,n)| (0..n).map(|k| b'a'+((i+k)%26) as u8).collect()).collect();
    assert_eq!(fs::read_dir(".")?.count(),0);
    // No production argument is used. The separate-HOME arm must reject
    // even an empty file list before touching any destination.
    assert_eq!(publish(ID,true,&[],&[0;SIZE]).unwrap_err().to_string(),
        "a separate HOME needs a paired image producer");
    assert!(publish(ID,false,&[],&[0;SIZE]).is_err());
    assert_eq!(fs::read_dir(".")?.count(),0);
    let marker=b"keep me";
    fs::write(FINAL,marker)?;
    assert!(materialize(ID,&plain(&files)).is_err());
    assert_eq!(fs::read(FINAL)?,marker);
    fs::remove_file(FINAL)?;
    fs::create_dir(STAGE)?;
    fs::write(TEMP,marker)?;
    assert!(materialize(ID,&plain(&files)).is_err());
    assert_eq!(fs::read(TEMP)?,marker);
    fs::remove_file(TEMP)?;
    fs::remove_dir(STAGE)?;
    fs::set_permissions(".",Permissions::from_mode(0o750))?;
    assert!(materialize(ID,&plain(&files)).is_err());
    fs::set_permissions(".",Permissions::from_mode(0o700))?;
    assert_eq!(fs::read_dir(".")?.count(),0);
    // A valid but sparse file from the standard formatter is unsuitable
    // for the current single-initialized-extent reader. Fail closed.
    let mut sparse = plain(&files);
    sparse[10].body=Some(&[0;8192]);
    let err=materialize(ID,&sparse).unwrap_err();
    assert!(err.to_string().contains("does not match"),"{err}");
    assert_eq!(fs::read_dir(".")?.count(),0);
    let mut wrong=plain(&files);
    wrong[9].mode=0o744;
    assert!(materialize(ID,&wrong).is_err());
    assert_eq!(fs::read_dir(".")?.count(),0);
    for fault in [1,2,3] {
        FAULT.store(fault,Ordering::Relaxed);
        let err=materialize(ID,&plain(&files)).unwrap_err();
        assert_eq!(FAULT.load(Ordering::Relaxed),0);
        if fault==1 {
            assert_eq!(err.kind(),io::ErrorKind::AlreadyExists);
            assert_eq!(fs::read(FINAL)?,b"prior");
            fs::remove_file(FINAL)?;
        } else {
            assert!(err.to_string().contains("cleanup or sync failed"),"{err}");
            assert!(absent(FINAL).is_ok() && absent(TEMP).is_ok());
            if fault==2 {
                assert_eq!(fs::read(".root.ext4.work/extra")?,b"prior");
                fs::remove_file(".root.ext4.work/extra")?;
                fs::remove_dir(STAGE)?;
            } else {
                assert!(err.to_string().contains("synthetic directory sync failure"));
            }
        }
        assert_eq!(fs::read_dir(".")?.count(),0);
    }
    println!("checksum=abc link-occupied=kept cleanup-error=rollback sync-error=rollback");
    // Still a conventional fresh ext4 volume with 20 innocuous members:
    // force the real 512-block reader limit without damaging metadata.
    let body=vec![b'm';65536];
    let mut big=vec![Member{path:"/",mode:0o755,body:None},
                     Member{path:"/home",mode:0o755,body:None}];
    for path in ["/a","/b","/c","/d","/e","/f","/g","/h","/i","/j","/k","/l","/m","/n","/o","/p","/q","/r"] {
        big.push(Member{path,mode:0o444,body:Some(&body)});
    }
    fs::DirBuilder::new().mode(0o700).create(STAGE)?;
    let file=OpenOptions::new().write(true).create_new(true).mode(0o600).open(TEMP)?;
    let meta=file.metadata()?;
    format(&file,&meta,ID,&big)?;
    drop(file);
    let mut header=[0u8;2048];
    File::open(TEMP)?.read_exact(&mut header)?;
    let sb=&header[1024..];
    let used=u32::from_le_bytes(sb[4..8].try_into().unwrap())-u32::from_le_bytes(sb[12..16].try_into().unwrap());
    assert_eq!(used,550);
    assert!(readback(&meta,ID,&big).unwrap_err().to_string().contains("does not match"));
    fs::remove_file(TEMP)?;
    fs::remove_dir(STAGE)?;
    assert!(materialize(ID,&big).unwrap_err().to_string().contains("does not match"));
    assert_eq!(fs::read_dir(".")?.count(),0);
    println!("fresh valid filesystem over-budget={used} limit=512 rejected after fsck");
    for count in [9,10] {
        let entries=plain(&files[..count]);
        materialize(ID,&entries)?;
        let meta=fs::symlink_metadata(FINAL)?;
        assert!(meta.is_file() && meta.nlink()==1 && meta.len()==IMAGE_BYTES as u64 && meta.mode()&0o7777==0o400);
        assert_eq!(fs::read_dir(".")?.count(),1);
        assert!(absent(STAGE).is_ok());
        let data=fs::read(FINAL)?;
        assert!(root_readback::matches(&data,ID,&entries));
        assert!(!root_readback::matches(&data[..data.len()-1],ID,&entries));
        for i in 0..16 {
            let mut id=ID; id[i]^=1;
            assert!(!root_readback::matches(&data,id,&entries));
        }
        for i in 0..entries.len() {
            let mut wrong=plain(&files[..count]);
            wrong[i].mode ^= 0o100;
            assert!(!root_readback::matches(&data,ID,&wrong));
            wrong[i].mode ^= 0o100;
            wrong[i].path="/never-added.txt";
            assert!(!root_readback::matches(&data,ID,&wrong));
            wrong.remove(i);
            assert!(!root_readback::matches(&data,ID,&wrong));
        }
        for i in 0..count {
            let mut changed=files[..count].to_vec();
            changed[i][0]^=1;
            assert!(!root_readback::matches(&data,ID,&plain(&changed)));
        }
        let sb=&data[1024..2048];
        let used=u32::from_le_bytes(sb[4..8].try_into().unwrap())-u32::from_le_bytes(sb[12..16].try_into().unwrap());
        let expected=270+files[..count].iter().map(|f| f.len().div_ceil(4096)).sum::<usize>();
        assert_eq!(used as usize,expected);
        println!("members={} blocks={used} readback=exact private-mode=0400 independent-id=16 modes={} names={} missing={} payload={count}",
            entries.len(),entries.len(),entries.len(),entries.len());
        fs::remove_file(FINAL)?;
    }
    files[0].push(b'x');
    assert!(materialize(ID,&plain(&files)).is_err());
    assert_eq!(fs::read_dir(".")?.count(),0);
    println!("paired HOME, no bodies, existing final, existing staging, wrong workspace mode, sparse, wrong /home mode, oversized: all rejected; no partial publication");
    Ok(())
}
