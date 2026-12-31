use std::num::NonZeroU32;
use first_account::HomeLocation;
use logind::bootstrap_v1::{Handoff, BYTES};
fn set64(b:&mut [u8], at:usize, n:u64){ b[at..at+8].copy_from_slice(&n.to_le_bytes()); }
fn frame(layout:u8, hz:u32)->[u8;BYTES] {
  let mut b=[0;BYTES];
  b[0]=1; b[2]=184; b[4]=5; b[6]=layout;
  b[8..12].copy_from_slice(&hz.to_le_bytes());
  set64(&mut b,16,20);set64(&mut b,24,19);set64(&mut b,32,10);set64(&mut b,40,12);
  for (i,v) in [1u8,2,3,4].into_iter().take(if layout==1 {2}else{4}).enumerate() {
   b[56+16*i..56+16*(i+1)].fill(v);
   b[120+16*i..120+16*(i+1)].fill(v);
  }
  if layout==2 {set64(&mut b,48,14);}
  b
}
fn main(){
 let mut cases=0;
 for layout in [1,2] {for clock in [1,100,u32::MAX] {
  let hz=NonZeroU32::new(clock).unwrap();
  let b=frame(layout,clock);
  let h=Handoff::decode(&b,hz).unwrap();
  let e=h.expected(); let a=h.binding();
  assert_eq!(a.view.root.volume,e.root);
  assert_eq!((a.service.get(),a.terminal.get(),a.view.root.view_generation.get(),a.view.root.mount_generation.get(),a.tick_hz),(20,19,10,12,hz));
  match a.view.home {
   HomeLocation::InRoot => assert!(layout==1 && e.home.is_none()),
   HomeLocation::Mounted(m) => {assert_eq!(layout,2);assert_eq!(Some(m.volume),e.home);assert_eq!(m.mount_generation.get(),14);assert_eq!(m.view_generation,a.view.root.view_generation);}
   _ => panic!("invalid HOME"),
  }
  cases+=1;
  let mut deny=|f:&[u8]| { assert!(Handoff::decode(f,hz).is_err());cases+=1; };
  for n in 0..BYTES {deny(&b[..n]);}
  for n in 1..9 {let mut w=b.to_vec(); w.resize(BYTES+n,0);deny(&w);}
  for i in (0..16).chain(56..BYTES) {
   let mut w=b;w[i]^=0x80;deny(&w); // compare both separately supplied identities, includes A padding
  }
  for (at,value) in [(16,0),(24,0),(32,0),(40,0),(16,19),(24,20),(24,12),(32,12),(40,10),
      (48,1),(48,12),(48,19),(48,20),(48,u64::MAX)] {
   let mut w=b;set64(&mut w,at,value);deny(&w);
  }
  if layout==2 {let mut w=b;set64(&mut w,48,0);deny(&w);}
  for i in 0..if layout==1 {2}else{4} {for v in [0,255] {
   let mut w=b;
   w[56+i*16..56+(i+1)*16].fill(v);w[120+i*16..120+(i+1)*16].fill(v);deny(&w);
  }}
  let n=if layout==1 {2}else{4};
  for i in 0..n {for j in i+1..n {
   let mut w=b;w[56+j*16..56+(j+1)*16].fill(i as u8+1);
   w[120+j*16..120+(j+1)*16].fill(i as u8+1);deny(&w);
  }}
 }}
 assert_eq!(cases,2166);
 println!("{cases} fixed-frame host cases; exact tuple decoded, malformed and mismatched frames rejected; no authority or kernel call");
}
