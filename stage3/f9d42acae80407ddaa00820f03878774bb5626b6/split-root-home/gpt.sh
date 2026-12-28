#!/bin/bash
set -eu
base="$(cd "$1" && pwd)"
o="$(mkdir -p "$2" && cd "$2" && pwd)"
c="$base/src/kernel"
{
cat <<'RS'
use std::collections::BTreeMap;
type Guid=[u8;16];
const ENTRIES:usize=128;
#[derive(Debug)] enum Status{BadTable}
use Status::BadTable;
fn valid(id:Guid)->bool{id!=[0;16]&&id!=[0xff;16]}
#[derive(Clone,Copy)] struct Partition{id:Guid,slot:u32,first:u32,blocks:u32}
impl Partition {
RS
sed -n '/^    fn matches(self, kind: Guid, row: /,/^    }/p' "$c/home_provider/volume.rs"
sed -n '/^    pub(crate) fn end(self)/p' "$c/home_provider/layout.rs"
echo '}'
sed -n '/^fn field<const/,/^struct Disk /p' "$c/partuuid.rs"|sed '$d'
sed -n '/^fn protective(/,/^fn scan(/p' "$c/partuuid.rs"|sed '$d'
sed -n '/^fn verified(/,/^}/p' "$c/home_provider/volume.rs"
cat <<'RS'
fn le(b:&mut[u8],n:usize,x:u64){b[n..n+8].copy_from_slice(&x.to_le_bytes());}
fn l(b:&mut[u8],n:usize,x:u32){b[n..n+4].copy_from_slice(&x.to_le_bytes());}
fn medium(id:Guid, p:Partition, kind:Guid)->BTreeMap<u32,[u8;512]> {
    let mut m=BTreeMap::new();
    let mut arr=[0;16384];
    let o=(p.slot as usize-1)*128;
    arr[o..o+16].copy_from_slice(&kind);arr[o+16..o+32].copy_from_slice(&p.id);
    le(&mut arr,o+32,p.first.into());le(&mut arr,o+40,(p.first+p.blocks*8-1).into());
    let sum=crc32(&arr);
    let mut z=[0u8;512];z[447..454].copy_from_slice(&[0,2,0,0xee,0xff,0xff,0xff]);
    l(&mut z,454,1);l(&mut z,458,255);z[510..].copy_from_slice(&[0x55,0xaa]);m.insert(0,z);
    for (lba,other,table) in [(1,255,2),(255,1,223)] {
        let mut h=[0u8;512];h[..8].copy_from_slice(b"EFI PART");
        l(&mut h,8,0x10000);l(&mut h,12,92);le(&mut h,24,lba);le(&mut h,32,other);
        le(&mut h,40,34);le(&mut h,48,222);h[56..72].copy_from_slice(&id);le(&mut h,72,table);
        l(&mut h,80,128);l(&mut h,84,128);l(&mut h,88,sum);
        let sig=crc32(&h[..92]);l(&mut h,16,sig);m.insert(lba as u32,h);
        for (i,p) in arr.chunks_exact(512).enumerate(){m.insert(table as u32+i as u32,p.try_into().unwrap());}
    }
    m
}
fn main(){
    let mut denied=0;
    for (id,p) in [([2;16],Partition{id:[6;16],slot:2,first:40,blocks:10}),
                   ([3;16],Partition{id:[8;16],slot:1,first:120,blocks:10})]{
        let kind=[4;16];let m=medium(id,p,kind);
        let mut n=0;
        assert!(verified(id,256,std::iter::once((p,kind)),|i,b|{n+=1;*b=m[&i];true}));
        assert_eq!(n,67);
        for fail in 1..=n{
            for short in [false,true]{
                let mut reads=0;
                assert!(!verified(id,256,std::iter::once((p,kind)),|i,b|{
                    reads+=1;
                    if reads==fail{if short{b[..511].copy_from_slice(&m[&i][..511]);}return false;}
                    *b=m[&i];true
                }));
                assert!(reads>=fail);
                denied+=1;
            }
        }
    }
    println!("unchanged GPT scanner: 2 complete pairs PASS, failure/short at every protective/primary/backup read refused={denied}");
}
RS
} >"$o/gpt.rs"
rustc -Dwarnings --edition=2021 -Cpanic=abort -Copt-level=2 "$o/gpt.rs" -o "$o/gpt"
"$o/gpt"
