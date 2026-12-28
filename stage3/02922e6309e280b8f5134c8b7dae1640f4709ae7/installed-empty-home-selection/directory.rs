// Host-only directory contract: a bare in-memory record array. No file,
// partition, device, deployment record, credential or authority provider.
#[cfg(test)]
mod directory_contract {
    use super::*;
    fn finalize(b: &mut Block) {
        let sum = crc(42, &b[..4084]);
        b[4092..].copy_from_slice(&sum.to_le_bytes());
    }

    fn entries(child: bool) -> Block {
        let mut b = [0; 4096];
        let mut record = |at: usize, ino: u32, span: u16, kind: u8, name: &[u8]| {
            b[at..at + 4].copy_from_slice(&ino.to_le_bytes());
            b[at + 4..at + 6].copy_from_slice(&span.to_le_bytes());
            b[at + 6] = name.len() as u8;
            b[at + 7] = kind;
            b[at + 8..at + 8 + name.len()].copy_from_slice(name);
        };
        record(0, 2, 12, 2, b".");
        record(12, 2, if child { 12 } else { 4072 }, 2, b"..");
        if child { record(24, 11, 4060, 1, b"note"); }
        b[4084..4092].copy_from_slice(&[0, 0, 0, 0, 12, 0, 0, 0xde]);
        finalize(&mut b);
        b
    }

    fn accepts(b: &Block, links: u32, allow_empty: bool) -> bool {
        let sb = Super { uuid: [0; 16], seed: 0, blocks: 0, inodes: 16, free_blocks: 0,
                         free_inodes: 0, table_end: 0, checksum: 0 };
        let gd = Group { bb_crc: 0, ib_crc: 0, dirs: 1, unused: 0 };
        let root = Inode { block: 0, second: 0, blocks: 1, seed: 42, links, uid: 0,
                           gid: 0, mode: 0o755, size: 4096 };
        let mut ids = [0; ENTRIES];
        directory(b, &root, &Route::root(0), &sb, &gd, &mut ids, None, None, allow_empty).is_ok()
    }

    #[test]
    fn conventional_empty_last_record_requires_explicit_directory_mode() {
        assert!(!accepts(&entries(false), 2, false));
        assert!(accepts(&entries(false), 2, true));
        for flag in [false, true] {
            assert!(accepts(&entries(true), 2, flag));
            for child in [false, true] {
                let b = entries(child);
                for links in [0, 1, 3, u32::MAX] { assert!(!accepts(&b, links, flag)); }
                // Regenerate a normal record checksum for every semantic rejection.
                for (at, wrong) in [(0, 0), (0, 11), (4, 16), (6, 2), (7, 1), (8, b'x'),
                                    (12, 0), (12, 11), (16, 13), (18, 1), (19, 1),
                                    (20, b'x'), (21, b'x'), (4088, 8), (4091, 0)] {
                    let mut other = b;
                    other[at] = wrong;
                    finalize(&mut other);
                    assert!(!accepts(&other, 2, flag), "field {at} flag {flag} child {child}");
                }
                let mut stale = b;
                stale[4092] ^= 1;
                assert!(!accepts(&stale, 2, flag));
            }
        }
    }
}
