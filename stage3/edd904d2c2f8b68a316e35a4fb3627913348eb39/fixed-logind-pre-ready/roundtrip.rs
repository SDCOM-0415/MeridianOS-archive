use std::num::NonZeroU32;
use first_account::HomeLocation;
use logind::bootstrap_v1::Handoff;
mod kernel_frame { include!(env!("FRAME_SOURCE")); }

fn main(){
 let mut cases=0;
 for layout in [1,2] { for clock in [1,10,100,u32::MAX] { for seed in 1..=32u64 {
   let mut expected=[0u8;64];
   for i in 0..if layout==1 {2}else{4} {expected[i*16..(i+1)*16].fill(seed as u8+i as u8);}
   let root=seed+10;
   let view=seed;
   let home=if layout==1 {0}else{seed+11};
   let alias=seed+15;
   let service=seed+16;
   let hz=NonZeroU32::new(clock).unwrap();
   let bytes=kernel_frame::encode(clock,service,alias,view,root,home,&[expected,expected]);
   let h=Handoff::decode(&bytes,hz).unwrap();
   let s=h.binding(); let d=h.expected();
   assert_eq!(d.root.partuuid, [seed as u8;16]);
   assert_eq!(d.root.fs_uuid, [seed as u8+1;16]);
   assert_eq!(s.view.root.volume,d.root);
   assert_eq!((s.service.get(),s.terminal.get(),s.view.root.view_generation.get(),s.view.root.mount_generation.get(),s.tick_hz),
              (service,alias,view,root,hz));
   if layout==1 { assert!(d.home.is_none()); assert_eq!(s.view.home,HomeLocation::InRoot); }
   else { match s.view.home {
       HomeLocation::Mounted(m) => { assert_eq!(Some(m.volume),d.home);
          assert_eq!((m.view_generation.get(),m.mount_generation.get()),(view,home)); },
       _ => panic!("missing HOME")
   } }
   let mut actual=expected; actual[0]^=0x80;
   let wrong=kernel_frame::encode(clock,service,alias,view,root,home,&[expected,actual]);
   assert!(Handoff::decode(&wrong,hz).is_err());
   cases+=2;
 }}}
 assert_eq!(cases,512);
 println!("{cases} kernel encoder → fixed logind decoder host cases; both layouts, matched and mismatched source IDs");
}
