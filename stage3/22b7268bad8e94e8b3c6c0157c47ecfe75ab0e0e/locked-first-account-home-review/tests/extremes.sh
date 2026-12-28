#!/bin/bash
set -eu
here="$(cd "$(dirname "$0")" && pwd)"
rlib=$1
out=$2
mkdir -p "$out"
{
  echo '#![allow(dead_code)]'
  sed '/^fn main()/,$d;s/^const T:u32=.*/const T:u32=0x7fff_fffc;/;s/^const FIRST:u64=.*/const FIRST:u64=u64::MAX-61;/;s/^const GEN:u32=.*/const GEN:u32=u32::MAX-185;/;s/FIRST+u64::from(k)-1/FIRST+(u64::from(k)-1)/g;s/FIRST+k as u64-1/FIRST+(k as u64-1)/g' "$here/locked-home-check.rs"
  cat <<'RS'
fn main(){
  let mut ws=Box::new(Workspace::EMPTY);
  for b in [false,true]{
    for k in [1,62]{
      let mut mem=Fixture::new(b,k,0,0,Shape::Normal);
      let f=mem.frame;
      let bytes=body(&f,k,NAME);
      let p=expectation(&f,k,&bytes);
      assert_eq!(verify(&mut mem,&p,&f,&mut ws),Ok(()));
      let point=f.home.unwrap_or(f.root);
      let found=home::lookup(&mut mem,&point.binding,NAME,&mut ws).unwrap().unwrap();
      assert_eq!(initial::lookup(&mut mem,&point.binding,NAME,p.parent,&mut ws),Ok(Some((found,T+2))));
      let end=p.marker.ticket.ids().unwrap();
      if k==62{
        assert_eq!(end.claim.get(),u64::MAX);
        assert_eq!(end.record.get(),u32::MAX-1);
        assert_eq!(end.home.get(),u32::MAX);
      }
      for step in 0..3{
        mem.reset();
        let mut pin=expectation(&f,k,&bytes);
        let t=&mut pin.marker.ticket;
        if step==0 {t.issued+=1;}
        if step==1 {t.first_claim=t.first_claim.checked_add(1).unwrap();}
        if step==2 {t.first_generation=t.first_generation.checked_add(1).unwrap();}
        assert_eq!(verify(&mut mem,&pin,&f,&mut ws),Err(Rejection::InvalidRequest));
        assert_eq!(mem.reads,0);
      }
      for large in [false,true]{
          mem.reset();
          let mut frame=f;
          frame.control.next=if large{u32::MAX}else{k as u32+1};
          frame.root.next=if large{u32::MAX}else if b{3}else{4};
          if let Some(h)=frame.home.as_mut(){h.next=if large{u32::MAX}else{2};}
          mem.frame=frame;
          let mut positions=vec![frame.control,frame.root];
          if let Some(h)=frame.home{positions.push(h);}
          for ((_,pages),point) in mem.views.iter_mut().zip(positions){
              be(pages.m.get_mut(&JOURNAL).unwrap(),24,point.next);
          }
          assert_eq!(verify(&mut mem,&p,&frame,&mut ws),Ok(()));
      }
    }
  }
  println!("PASS extreme ordinal=1,62 A+B max_time=2147483647 max_claim=true max_generation=true clean_seq=min,max accepted=12 pre_read_refusal=12");
}
RS
} > "$out/high.rs"
rustc --edition=2021 -Dwarnings -Copt-level=2 -Cpanic=abort -Coverflow-checks=yes \
   --extern "meridian_slot=$rlib" "$out/high.rs" -o "$out/high"
"$out/high"
