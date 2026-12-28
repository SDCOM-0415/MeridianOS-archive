// Test-only copy. No deployment plan, record, package, image or credential.
use super::{compare_copy, member, sha256, Artifact, SIZE};
use std::{fs,io::Write,os::unix::fs::{OpenOptionsExt, PermissionsExt}};

fn ordinary(path: &str, mode: u16, bytes: &[u8]) {
    let mut handle = fs::OpenOptions::new().create_new(true).write(true).mode(0o600)
        .open(path).unwrap();
    handle.write_all(bytes).unwrap();
    handle.set_permissions(fs::Permissions::from_mode(u32::from(mode))).unwrap();
}

#[test]
fn checked_lengths_modes_and_bytes() {
    let owner = fs::metadata(".").unwrap();
    let mut totals = (0u32, 0u32);
    for mode in [0o444, 0o555, 0o644] {
        for n in [0usize, 1, 2, 63, 64, 65, 1023, 1024, 1025, SIZE-1, SIZE, SIZE+1,
                  4095, 4096, 4097, 8191, 8192, 8193, 65535, 65536, 65537] {
            let name = format!("data-{mode}-{n}");
            let data: Vec<_> = (0..n).map(|i| ((i * 71 + 13) & 255) as u8).collect();
            ordinary(&name, mode, &data);
            let result = member(&name, &owner, mode, n as u64);
            if (1..=65536).contains(&n) {
                assert_eq!(result.unwrap(),data);
                totals.0+=1;
            } else {
                assert!(result.is_err());
                totals.1+=1;
            }
            for wrong in [n as u64 + 1, if n > 0 { n as u64 - 1 } else { u64::MAX }] {
                assert!(member(&name,&owner,mode,wrong).is_err());
                totals.1+=1;
            }
            assert!(member(&name, &owner, mode ^ 0o100, n as u64).is_err());
            totals.1+=1;
            assert_eq!(fs::read(&name).unwrap(),data);
        }
    }
    assert_eq!(totals,(57,195));
    println!("regular files: {} matched, {} refused; source contents unchanged",totals.0,totals.1);
}

#[test]
fn fixed_copy_is_exact() {
    // Intentionally not a valid MRDSYS file. Only this private comparison is under test.
    let owner = fs::metadata(".").unwrap();
    let body: [u8; SIZE] = std::array::from_fn(|i| ((i*41 + 23) & 255) as u8);
    let item = Artifact {bytes: SIZE as u64, sha256: sha256(&body[..]).unwrap()};
    ordinary("copy", 0o444, &body);
    assert!(compare_copy("copy", &owner, item, Some(&body)).is_ok());
    assert!(compare_copy("copy", &owner, item, None).is_err());
    for i in 0..SIZE {
        let mut other = body;
        other[i] ^= 1;
        assert!(compare_copy("copy",&owner,item,Some(&other)).is_err());
    }
    let mut mismatch = item;
    mismatch.sha256[0] ^= 1;
    assert!(compare_copy("copy",&owner,mismatch,Some(&body)).is_err());
    for bytes in [SIZE as u64-1, SIZE as u64+1] {
        assert!(compare_copy("copy",&owner,Artifact {bytes,..item},Some(&body)).is_err());
    }
    assert_eq!(fs::read("copy").unwrap(),body);
    println!("ordinary copy: 1 match; {SIZE} byte positions, absent original, digest mismatch and 2 length mismatches refused");
}

#[test]
fn missing_and_multiply_linked() {
    let owner = fs::metadata(".").unwrap();
    assert!(member("absent",&owner,0o444,1).is_err());
    ordinary("one",0o444,b"x");
    fs::hard_link("one", "two").unwrap();
    for name in ["one","two"] {
        assert!(member(name,&owner,0o444,1).is_err());
        assert_eq!(fs::read(name).unwrap(),b"x");
    }
    println!("ordinary files: 1 absent path and 2 names for one multi-link inode refused");
}
