// Test module appended to a disposable copy of root_image.rs. No valid
// deployment, ELF, manifest, protected record or authority enters the test.
use super::*;
use std::{env, path::PathBuf};
const ID: [u8; 16] = [0x51; 16];

// Independent fixture executor, not the receiver's trusted command().
// Only runs the private recipe against an exclusive, new ordinary file.
fn external(tool: &str, args: &[&str], body: Option<&[u8]>, path: &str) -> String {
    let prefix = PathBuf::from(env::var_os("E2TOOLS").unwrap());
    assert!(prefix.is_absolute() && matches!(path, TEMP | HOME));
    assert!(matches!(tool, "mke2fs" | "debugfs" | "e2fsck"));
    let mut proc = Command::new(prefix.join("usr/sbin").join(tool))
        .env_clear().env("LC_ALL","C").env("TZ","UTC")
        .env("MKE2FS_CONFIG",prefix.join("etc/mke2fs.conf"))
        .env("LD_LIBRARY_PATH",prefix.join("usr/lib/x86_64-linux-gnu"))
        .args(args).arg(path).stdin(if body.is_some() { Stdio::piped() } else { Stdio::null() })
        .stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    if let Some(v) = body { proc.stdin.take().unwrap().write_all(v).unwrap(); }
    let output = proc.wait_with_output().unwrap();
    assert!(output.status.success(), "{tool}: {:?}", output.status);
    String::from_utf8(output.stdout).unwrap()
}

fn number(raw: &[u8], off: usize) -> u32 {
    u32::from_le_bytes(raw[off..off+4].try_into().unwrap())
}

fn clean() { assert_eq!(fs::read_dir(".").unwrap().count(), 0); }

fn sample(source: Contents<'_>, mutation: &str, name: &str, attr: u32, pass: bool) {
    let owner = private_workspace().unwrap();
    clean();
    fs::DirBuilder::new().mode(0o700).create(STAGE).unwrap();
    check_stage(&owner).unwrap();
    let path = source.path();
    let mut original = None;
    let f = create(path, &owner, &mut original).unwrap();
    f.set_len(IMAGE_BYTES as u64).unwrap();
    populate(ID, source, |tool, args, body| {
        let mut local = args.to_vec();
        if tool == "mke2fs" && mutation == "old-order" {
            // Add only the required flag to the ordinary late-/home recipe.
            let i = local.iter().position(|&x| x == "-O").unwrap();
            local[i+1] = "none,filetype,extent,64bit,extra_isize,metadata_csum,ext_attr";
        }
        external(tool, &local, body, path);
        Ok(())
    }).unwrap();
    if !matches!(mutation, "" | "old-order") {
        external("debugfs", &["-w","-R",mutation], None, path);
    }
    f.set_permissions(Permissions::from_mode(0o400)).unwrap();
    f.sync_all().unwrap();
    drop(f);
    check_file(path, original.as_ref().unwrap(), 0o400, IMAGE_BYTES).unwrap();
    external("e2fsck", &["-fn"], None, path);
    let mut data = fs::read(path).unwrap();
    let used = number(&data,1028) - number(&data,1036);
    assert_eq!(number(&data, 1024+0x5c), attr);
    assert_eq!(data.len(), IMAGE_BYTES);
    let mut summary = String::new();
    if path == TEMP {
        let tree = external("debugfs", &["-R","ls -l /"], None, path);
        for folder in ["root","home","accounts","credentials"] {
            if let Some(line) = tree.lines().find(|s| s.split_whitespace().last()==Some(folder)) {
                let n = line.split_whitespace().next().unwrap().parse::<u32>().unwrap();
                summary.push_str(&format!(" {folder}={n}"));
                if mutation == "old-order" && folder == "home" { assert_eq!(n,11); }
            }
        }
    }
    #[cfg(mrd_offline_login)] {
        let mode = match source {
            Contents::Sample(volume, list) => {
                assert!(!root_readback::matches(&data, ID, list));
                let wrong = match volume {
                    LoginVolume::RootA => LoginVolume::RootB,
                    LoginVolume::RootB => LoginVolume::RootA,
                    LoginVolume::Home => LoginVolume::RootA,
                };
                assert!(!wrong.empty_slots(&data, ID, list));
                match volume {
                    LoginVolume::RootA => 3,
                    LoginVolume::RootB => 2,
                    LoginVolume::Home => {
                        assert!(!root_readback::empty_home(&data, ID));
                        if pass {
                            assert!(data[3*4096+1] & 4 == 0); // unused inode 11
                            assert!(data[3*4096+1] & 8 == 0); // usable inode 12
                        }
                        1
                    }
                }
            }
            Contents::Root(list) if mutation=="old-order" => {
                assert!(!LoginVolume::RootA.empty_slots(&data,ID,list));
                3
            }
            Contents::Root(list) => {
                assert!(!LoginVolume::RootA.empty_slots(&data, ID, list));
                assert!(!LoginVolume::RootB.empty_slots(&data, ID, list));
                0
            }
            Contents::EmptyHome => {
                let blank = [Member { path:"/",mode:0o755,body:None }];
                assert!(!LoginVolume::Home.empty_slots(&data, ID, &blank));
                0
            }
        };
        assert!(used+mode <= 512);
        summary.push_str(&format!(" needed={mode}"));
    }
    assert_eq!(source.matches(&data, ID), pass, "{name}");
    if pass {
        assert!(!source.matches(&data[..data.len()-1], ID));
        assert!(!source.matches(&data, [0x52;16]));
        for off in [1024+0x5c, 4096, 8192, 12288, 4*4096+256] {
            data[off] ^= 1;
            assert!(!source.matches(&data, ID));
            data[off] ^= 1;
        }
    }
    clear_stage([(path,&original)]).unwrap();
    File::open(".").unwrap().sync_all().unwrap();
    clean();
    println!("{name}: fsck=clean compat={attr} used={used}/512{summary} accepted={pass} stage=absent");
}

#[test]
fn inert() {
    clean();
    let count = 8 + usize::from(cfg!(os_installed_command));
    let files = (0..count).map(|i| format!("Inert text {i}\n").into_bytes()).collect::<Vec<_>>();
    let body = [b'!';SIZE]; // not an MRDSYS structure
    let members = layout(&files, &body).unwrap();
    sample(Contents::Root(&members), "", "old-root", 0, true);
    sample(Contents::EmptyHome, "", "old-home", 0, true);
    #[cfg(mrd_offline_login)] {
        let blank = [Member { path:"/",mode:0o755,body:None }];
        let mut entries = members;
        for path in ["/accounts","/credentials"] {
            entries.push(Member { path,mode:0o700,body:None });
        }
        let a = Contents::Sample(LoginVolume::RootA,&entries);
        let b = Contents::Sample(LoginVolume::RootB,&entries);
        let h = Contents::Sample(LoginVolume::Home,&blank);
        sample(a, "", "A-ROOT", 8, true);
        sample(b, "", "B-ROOT", 0, true);
        sample(h, "", "B-HOME", 8, true);
        sample(Contents::Root(&entries), "old-order", "A-late-home", 8, false);
        sample(a, "set_inode_field /accounts mode 040755", "open-anchor", 8, false);
        sample(a, "set_inode_field /credentials uid 1", "wrong-uid", 8, false);
        sample(a, "mkdir /credentials/extra", "nonempty-anchor", 8, false);
        sample(b, "mkdir /home/extra", "shadowed-entry", 0, false);
        sample(h, "mkdir /home", "nested-home", 8, false);
        sample(h, "ea_set / user.inert value", "actual-attribute", 8, false);
        sample(a, "set_inode_field /root mode 040755", "open-admin-home", 8, false);
        let r = Volume { partuuid:[0x41;16],fs_uuid:ID };
        let v = Volume { partuuid:[0x42;16],fs_uuid:[0x52;16] };
        for path in [FINAL,DISK,"dual.raw",STAGE] {
            fs::write(path,b"Inert").unwrap();
            assert_eq!(preflight(r,Some(v),&files,&body).unwrap_err().kind(),io::ErrorKind::AlreadyExists);
            assert_eq!(&fs::read(path).unwrap(),b"Inert");
            fs::remove_file(path).unwrap();
            clean();
        }
        for h in [None,Some(v)] {
            assert!(preflight(r,h,&files[1..],&body).is_err());
            clean();
            let missing = ["mke2fs","debugfs","e2fsck"].into_iter().any(|s| tool(s).is_err());
            let result = preflight(r,h,&files,&body);
            assert_eq!(result.is_err(),missing, "trusted host tools required");
            clean();
            println!("unmodified internal preflight: B={} trusted-tools={} accepted={} stage=absent",
                h.is_some(), !missing, result.is_ok());
        }
        fs::create_dir(STAGE).unwrap();
        let sentinel = format!("{STAGE}/keep");
        fs::write(&sentinel,b"Inert").unwrap();
        assert_eq!(preflight(r,None,&files,&body).unwrap_err().kind(),io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read(&sentinel).unwrap(),b"Inert");
        fs::remove_file(sentinel).unwrap();
        fs::remove_dir(STAGE).unwrap();
        fs::set_permissions(".",Permissions::from_mode(0o750)).unwrap();
        assert!(preflight(r,None,&files,&body).unwrap_err().to_string().contains("0700 workspace"));
        clean();
        fs::set_permissions(".",Permissions::from_mode(0o700)).unwrap();
        fs::write("note",b"abc").unwrap();
        fs::set_permissions("note",Permissions::from_mode(0o444)).unwrap();
        let f = File::open("note").unwrap();
        let metadata = fs::metadata("/usr/bin").unwrap();
        assert_ne!(metadata.uid(),f.metadata().unwrap().uid());
        assert!(super::super::member("note",&metadata,0o444,3).is_err());
        println!("preexisting directory sentinel kept; 0750 workspace and foreign owner metadata rejected");
        assert!(input("note",&f,3).is_ok());
        assert!(input("note",&f,2).is_err());
        std::os::unix::fs::symlink("note","link").unwrap();
        assert!(input("link",&f,3).is_err());
        fs::remove_file("link").unwrap();
        fs::hard_link("note","copy").unwrap();
        assert!(input("note",&f,3).is_err());
        fs::remove_file("copy").unwrap();
        fs::rename("note","before").unwrap();
        fs::write("note",b"abc").unwrap();
        fs::set_permissions("note",Permissions::from_mode(0o444)).unwrap();
        assert!(input("note",&f,3).is_err());
        for mode in [0o644,0o400,0o555,0o600] {
            fs::set_permissions("before",Permissions::from_mode(mode)).unwrap();
            assert!(input("before",&f,3).is_err());
        }
        drop(f);
        fs::remove_file("note").unwrap();
        fs::remove_file("before").unwrap();
        clean();
        println!("stale paths=4 refused; wrong file count=2 refused; private input=1 valid, 8 refused");
    }
}
