// One synthetic, in-memory, separate HOME. No system volume, raw or file-backed I/O.
use std::collections::BTreeMap;
use super::{Page, ID};

pub type Image = BTreeMap<u32, Page>;

fn crc(mut sum: u32, bytes: &[u8]) -> u32 {
    for &b in bytes {
        sum ^= u32::from(b);
        for _ in 0..8 { sum = (sum >> 1) ^ if sum & 1 == 1 { 0x82f63b78 } else { 0 }; }
    }
    sum
}
fn word(b: &mut [u8], i: usize, v: u16) { b[i..i+2].copy_from_slice(&v.to_le_bytes()); }
fn set(b: &mut [u8], i: usize, v: u32) { b[i..i+4].copy_from_slice(&v.to_le_bytes()); }
fn split(b: &mut [u8], i: usize, j: usize, n: u32) {
    word(b, i, n as u16); word(b, j, (n >> 16) as u16);
}
pub fn get(b: &[u8], i: usize) -> u32 { u32::from_le_bytes(b[i..i+4].try_into().unwrap()) }
fn seal(raw: &mut [u8], n: u32) -> u32 {
    let seed = crc(crc(crc(!0, &ID.fs_uuid), &n.to_le_bytes()), &raw[100..104]);
    split(raw, 124, 130, 0);
    let c = crc(seed, raw);
    split(raw, 124, 130, c);
    seed
}
pub fn with_version(mut p: Image, version: u64) -> Image {
    let f = &mut p.get_mut(&4).unwrap()[3072..3328];
    set(f, 36, version as u32); set(f, 152, (version >> 32) as u32); seal(f, 13);
    p
}

fn dir(entries: &[(u32, &[u8])], seed: u32) -> Page {
    let mut p = [0; 4096];
    let mut off = 0;
    for (i, &(n, name)) in entries.iter().enumerate() {
        let len = if i+1 == entries.len() { 4084-off } else { (8+name.len()).next_multiple_of(4) };
        set(&mut p, off, n);
        word(&mut p, off+4, len as u16);
        p[off+6] = name.len() as u8;
        p[off+7] = 2;
        p[off+8..off+8+name.len()].copy_from_slice(name);
        off += len;
    }
    p[4088] = 12;
    p[4091] = 0xde;
    let c = crc(seed, &p[..4084]);
    set(&mut p, 4092, c);
    p
}
fn bitmap(occupied: usize, bits: usize) -> Page {
    let mut p = [255; 4096];
    for i in occupied..bits { p[i/8] &= !(1 << (i%8)); }
    p
}
pub fn fresh() -> Image {
    let mut p = Image::new();
    let mut table = [0; 4096];
    for (n, mode, uid, links, block, count) in [
        (2u32, 0o40755, 0, 4, 6, 1), (8, 0o100600, 0, 1, 9, 1024),
        (11, 0o40700, 0, 2, 7, 1), (12, 0o40700, 1000, 2, 8, 1),
    ] {
        let at = (n as usize-1)*256;
        let raw = &mut table[at..at+256];
        for (i,v) in [(0,mode),(2,uid),(24,uid),(26,links),(40,0xf30a),(42,1),(44,4),
                      (56,count as u16),(128,32)] { word(raw, i, v); }
        for (i,v) in [(4,count*4096),(8,1),(12,1),(16,1),(28,count*8),(32,0x80000),(36,1),
                      (60,block),(100,n+11),(144,1)] { set(raw, i, v); }
        if n == 12 {
            set(raw, 160, 0xea020000); raw[164] = 13; raw[165] = 4;
            word(raw, 166, 84); set(raw, 172, 8);
            raw[180..193].copy_from_slice(b"meridian.home");
            raw[248..].copy_from_slice(&42u64.to_le_bytes());
        }
        let key = seal(raw, n);
        if n == 2 {
            p.insert(block, dir(&[(2,b"."),(2,b".."),(11,b"lost+found"),(12,b"alice")], key));
        } else if n != 8 {
            p.insert(block, dir(&[(n,b"."),(2,b"..")], key));
        }
    }
    let mut head = [0; 4096];
    for (i,v) in [(0,0xc03b3998u32),(4,4),(12,4096),(16,1024),(20,1),(24,10),(64,1)] {
        head[i..i+4].copy_from_slice(&v.to_be_bytes());
    }
    head[48..64].copy_from_slice(&ID.fs_uuid);
    p.insert(9, head);
    let mut first = [0; 4096];
    let s = &mut first[1024..2048];
    let free = ID.blocks - 1033;
    for (i,v) in [(0,32),(4,ID.blocks),(12,free),(16,20),(0x18,2),(0x1c,2),(0x20,32768),
                  (0x24,32768),(0x28,32),(0x30,1),(0x4c,1),(0x54,11),(0x5c,12),(0x60,0xc2),
                  (0x64,0x440),(0xe0,8),(0x14c,1024*4096)] { set(s, i, v); }
    for (i,v) in [(0x38,0xef53),(0x3a,1),(0x58,256),(0xfe,64),(0x15c,32),(0x15e,32)] {
        word(s, i, v);
    }
    s[0x175] = 1; s[0xfd] = 1;
    s[0x68..0x78].copy_from_slice(&ID.fs_uuid);
    s[0x10c..0x148].copy_from_slice(&table[7*256+40..7*256+100]);
    let c = crc(!0, &s[..0x3fc]);
    set(s, 0x3fc, c);
    p.insert(0, first);
    p.insert(2, bitmap(1033, ID.blocks as usize));
    p.insert(3, bitmap(12, 32));
    p.insert(4, table);
    let mut g = [0; 4096];
    set(&mut g, 0, 2); set(&mut g, 4, 3); set(&mut g, 8, 4);
    for (i,v) in [(12,free as u16),(14,20),(16,3),(18,4),(28,20)] { word(&mut g, i, v); }
    let seed = crc(!0, &ID.fs_uuid);
    split(&mut g, 24, 56, crc(seed, &p[&2]));
    split(&mut g, 26, 58, crc(seed, &p[&3][..4]));
    let c = crc(crc(seed, &[0;4]), &g[..64]);
    word(&mut g, 30, c as u16);
    p.insert(1, g);
    p
}
