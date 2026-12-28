// Compiled only in a disposable host test, never in the receiver.
// No actual authorization, sealed PE, login record or device is supplied.
use super::*;
use std::{env, ffi::OsStr, path::PathBuf};
const ID:[u8;16]=[0x53;16];
const SECOND:[u8;16]=[0x63;16];
const EXTRA:[&str;6]=["/usr/bin","/usr/lib","/var","/mnt","/media","/opt"];

fn independent(rows:&[Member<'_>]) {
    let mut expected=vec![
        ("/",0o755,true),("/bin",0o755,true),("/bin/mrdsh",0o555,false),
        ("/etc",0o755,true),("/etc/meridian",0o755,true),
        ("/etc/meridian/defaults.conf",0o644,false),("/sbin",0o755,true),
        ("/sbin/deviced",0o555,false),("/sbin/init",0o555,false),
        ("/sbin/logind",0o555,false),("/sbin/mountd",0o555,false),
        ("/usr",0o755,true),("/usr/share",0o755,true),("/usr/share/meridian",0o755,true),
        ("/usr/share/meridian/LICENSE",0o444,false),("/usr/share/meridian/MERIDIAN.RSC",0o444,false),
        ("/usr/share/meridian/system.manifest",0o444,false)];
    if cfg!(os_installed_command) { expected.push(("/bin/mrdargs",0o555,false)); }
    expected.extend([("/home",0o755,true),("/root",0o700,true)]);
    if cfg!(mrd_offline_dirs) { expected.extend(EXTRA.map(|name|(name,0o755,true))); }
    assert_eq!(rows.len(),expected.len());
    for &(path,mode,dir) in &expected {
        assert_eq!(rows.iter().filter(|m| (m.path,m.mode,m.body.is_none())==(path,mode,dir)).count(),1);
    }
    for b in [false,true] {
        let version=if cfg!(mrd_offline_dirs){2}else{1};
        let mut text=format!("MRD-TARGET-LAYOUT\t{version}\tHOME={}\tROOT={}\n",u8::from(b),expected.len());
        if b { text.push_str("HOME\tdir\t0755\t.\n"); }
        for &(path,mode,dir) in &expected {
            let t=if dir {"dir"}else{"file"};
            let s=if path=="/" {"."}else{&path[1..]};
            text+=&format!("ROOT\t{t}\t{mode:04o}\t{s}\n");
        }
        assert_eq!(&super::super::target_layout(b).unwrap(),text.as_bytes());
        println!("exact target table: v{version} B={b} root={} bytes={} OK",expected.len(),text.len());
    }
}

// An independent executor of the production recipe only; never passed
// to the command runner or used for an actual receiver invocation.
fn fixture_tool(name:&str,args:&[&str],input:Option<&[u8]>,path:&str)->String {
    assert!(matches!(name,"mke2fs"|"debugfs"|"e2fsck") && matches!(path,TEMP|HOME));
    let p=PathBuf::from(env::var_os("E2TOOLS").unwrap());
    assert!(p.is_absolute());
    let mut child=Command::new(p.join("usr/sbin").join(name)).env_clear()
        .env("LC_ALL","C").env("TZ","UTC").env("MKE2FS_CONFIG",p.join("etc/mke2fs.conf"))
        .env("LD_LIBRARY_PATH",p.join("usr/lib/x86_64-linux-gnu")).args(args).arg(path)
        .stdin(if input.is_some(){Stdio::piped()}else{Stdio::null()})
        .stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    if let Some(data)=input {child.stdin.take().unwrap().write_all(data).unwrap();}
    let r=child.wait_with_output().unwrap();
    assert!(r.status.success(),"{name} {:?}",r.status);
    String::from_utf8(r.stdout).unwrap()
}

fn sample(source:Contents<'_>,id:[u8;16],change:&str,ok:bool)->Vec<u8> {
    let owner=private_workspace().unwrap();
    assert_eq!(fs::read_dir(".").unwrap().count(),0);
    fs::DirBuilder::new().mode(0o700).create(STAGE).unwrap();
    check_stage(&owner).unwrap();
    let mut original=None;
    let path=source.path();
    let f=create(path,&owner,&mut original).unwrap();
    f.set_len(IMAGE_BYTES as u64).unwrap();
    populate(id,source,|name,args,input|{fixture_tool(name,args,input,path);Ok(())}).unwrap();
    if !change.is_empty() { fixture_tool("debugfs",&["-w","-R",change],None,path); }
    f.set_permissions(Permissions::from_mode(0o400)).unwrap();
    f.sync_all().unwrap();
    drop(f);
    check_file(path,original.as_ref().unwrap(),0o400,IMAGE_BYTES).unwrap();
    fixture_tool("e2fsck",&["-fn"],None,path);
    let data=fs::read(path).unwrap();
    let little=|n:usize|u32::from_le_bytes(data[n..n+4].try_into().unwrap());
    let used=little(1028)-little(1036);
    assert_eq!(source.matches(&data,id),ok,"{change}");
    if ok {
        assert!(used<=512 && !source.matches(&data[..data.len()-1],id));
        assert!(!source.matches(&data,[0x71;16]));
        if cfg!(mrd_offline_dirs) && matches!(source,Contents::Root(_)) {
            for dir in EXTRA {
                let out=fixture_tool("debugfs",&["-R",&format!("ls -p {dir}")],None,path);
                let entries:Vec<_>=out.lines().filter(|s|!s.is_empty())
                    .map(|line|line.split('/').collect::<Vec<_>>()).collect();
                assert_eq!(entries.len(),2,"{dir} {out:?}");
                assert_eq!(&entries[0][2..6],&["040755","0","0","."]);
                assert_eq!(entries[1][5],"..");
            }
        }
    }
    clear_stage([(path,&original)]).unwrap();
    File::open(".").unwrap().sync_all().unwrap();
    println!("{path} fsck=clean used={used}/512 change={change:?} accept={ok}");
    data
}

fn carrier(root:&[u8],second:Option<&[u8]>,list:&[Member<'_>]) {
    let separate=second.is_some();
    let tail=if separate {vec!["260096".into()]}else{vec![]};
    let ids=Parameters::parse(OsStr::new("10101010-2020-3030-4040-505050505050"),
        OsStr::new("60606060-7070-8080-9090-a0a0a0a0a0a0"),
        OsStr::new(if separate{"393216"}else{"262144"}),OsStr::new("129024"),&tail).unwrap();
    let pe=[b'?';1024];  // intentionally not an executable
    let v=Volume{partuuid:[0x51;16],fs_uuid:ID};
    let h=second.map(|_|Volume{partuuid:[0x61;16],fs_uuid:SECOND});
    let pack=Carrier::new(ids,v,h,&pe).unwrap();
    let path="inert";
    let mut f=OpenOptions::new().create_new(true).write(true).mode(0o600).open(path).unwrap();
    pack.write(&mut f,root,second).unwrap();
    f.sync_all().unwrap();
    drop(f);
    let read=|files:&[Member<'_>]|pack.readback(&mut File::open(path).unwrap(),root,second,files);
    read(list).unwrap();
    assert!(read(&list[..list.len()-1]).is_err());
    fs::remove_file(path).unwrap();
    println!("inert carrier B={separate} bytes={} readback OK, missing final row rejected",pack.bytes());
}

#[test]
fn run() {
    let count=8+usize::from(cfg!(os_installed_command));
    let files=(1..=count).map(|i|format!("Inert sample {i}").into_bytes()).collect::<Vec<_>>();
    let body=[b'!';SIZE]; // deliberately not a valid MRDSYS
    let original=layout(&files,&body).unwrap();
    assert_eq!(original.len(),count+11);
    assert!(original.iter().all(|x|!EXTRA.contains(&x.path)));
    let standard=layout(&files,&body).unwrap();
    #[cfg(mrd_offline_dirs)]
    let standard=with_system_dirs(standard);
    independent(&standard);
    let root=sample(Contents::Root(&standard),ID,"",true);
    let home=sample(Contents::EmptyHome,SECOND,"",true);
    assert!(!root_readback::matches(&home,SECOND,&standard));
    assert!(!root_readback::empty_home(&root,ID));
    if env::var_os("TEST_CARRIER").is_some() {
        carrier(&root,None,&standard);
        carrier(&root,Some(&home),&standard);
    }
    drop(home);
    #[cfg(mrd_offline_dirs)] {
        assert!(!root_readback::matches(&root,ID,&original));
        for n in 0..EXTRA.len() {
            let mut rows=with_system_dirs(layout(&files,&body).unwrap());
            let i=n+original.len();
            assert_eq!(rows[i].path,EXTRA[n]);
            rows[i].mode=0o700;
            assert!(!root_readback::matches(&root,ID,&rows));
            rows[i].mode=0o755;
            rows[i].body=Some(b"x");
            assert!(!root_readback::matches(&root,ID,&rows));
            rows.remove(i);
            assert!(!root_readback::matches(&root,ID,&rows));
        }
        let mut rows=with_system_dirs(layout(&files,&body).unwrap());
        rows.swap(original.len(),original.len()+1);
        assert!(!root_readback::matches(&root,ID,&rows));
        rows.swap(original.len(),original.len()+1);
        rows.push(Member{path:"/extra",mode:0o755,body:None});
        assert!(!root_readback::matches(&root,ID,&rows));
        println!("ordinary image reader refuses old shape, 18 individual member changes, reordered and extra rows");
    }
    drop(root);
    if env::var_os("TEST_FAST").is_some() {return;}
    #[cfg(mrd_offline_dirs)] {
        drop(sample(Contents::Root(&original),ID,"",false));
        for change in ["rmdir /usr/bin","rmdir /usr/lib","rmdir /var","rmdir /mnt","rmdir /media","rmdir /opt",
                       "mkdir /usr/lib/extra","mkdir /opt/data","mkdir /home/nested",
                       "set_inode_field /mnt uid 1","set_inode_field /media gid 1",
                       "set_inode_field /usr/bin mode 040700"] {
            drop(sample(Contents::Root(&standard),ID,change,false));
        }
        let mut wrong=with_system_dirs(layout(&files,&body).unwrap());
        wrong[original.len()].path="/other";
        drop(sample(Contents::Root(&wrong),ID,"",false));
    }
    #[cfg(not(mrd_offline_dirs))] {
        let mut enlarged=layout(&files,&body).unwrap();
        enlarged.extend(EXTRA.map(|path|Member{path,mode:0o755,body:None}));
        drop(sample(Contents::Root(&enlarged),ID,"",false));
    }
    #[cfg(mrd_offline_login)] {
        let mut ls=layout(&files,&body).unwrap();
        for path in ["/accounts","/credentials"] {
            ls.push(Member{path,mode:0o700,body:None});
        }
        for vol in [LoginVolume::RootA,LoginVolume::RootB] {
            let staging=sample(Contents::Sample(vol,&ls),ID,"",true);
            assert!(!root_readback::matches(&staging,ID,&ls));
            assert!(!vol.empty_slots(&staging,ID,&standard));
        }
        let blank=[Member{path:"/",mode:0o755,body:None}];
        drop(sample(Contents::Sample(LoginVolume::Home,&blank),SECOND,"",true));
    }
    let v=Volume{partuuid:[0x51;16],fs_uuid:ID};
    let other=Volume{partuuid:[0x61;16],fs_uuid:SECOND};
    assert!(publish(v,Some(other),&files,&body,None).is_err());
    assert!(publish(v,None,&files[1..],&body,None).is_err());
    fs::write(FINAL,b"keep").unwrap();
    assert_eq!(publish(v,None,&files,&body,None).unwrap_err().kind(),io::ErrorKind::AlreadyExists);
    assert_eq!(fs::read(FINAL).unwrap(),b"keep");
    fs::remove_file(FINAL).unwrap();
    fs::create_dir(STAGE).unwrap();
    fs::write(format!("{STAGE}/note"),b"keep").unwrap();
    assert!(publish(v,None,&files,&body,None).is_err());
    assert_eq!(fs::read(format!("{STAGE}/note")).unwrap(),b"keep");
    fs::remove_file(format!("{STAGE}/note")).unwrap();
    fs::remove_dir(STAGE).unwrap();
    if ["mke2fs","debugfs","e2fsck"].iter().any(|name|tool(name).is_err()) {
        assert!(publish(v,None,&files,&body,None).is_err());
        println!("fixed host installation unavailable: unmodified publisher refused and cleaned up");
    }
    assert_eq!(fs::read_dir(".").unwrap().count(),0);
}
