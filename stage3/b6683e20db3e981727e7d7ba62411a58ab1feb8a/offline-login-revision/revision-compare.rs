#![forbid(unsafe_code)]
use std::num::{NonZeroU64 as Serial,NonZeroU32};
use first_account::{Deployment, Volume, Mount, View, HomeLocation, Home, Name, CATALOGUE, DIRECTORY};
use logind::{Binding, Challenge, Account, PasswordRef, Request, Identity};
use login_password_slot::offline_v1::revision_v1::*;
fn main(){
 let serial=|x| Serial::new(x).unwrap(); let mut count=0;
 macro_rules! t { ($x:expr) => {{assert!($x);count+=1;}} }
 for separate in [false,true] { for phase in [Pending::Submitted,Pending::Drawn] {
  let root=Volume{partuuid:[1;16],fs_uuid:[2;16]};
  let hv=Volume{partuuid:[3;16],fs_uuid:[4;16]};
  let d=Deployment{root,home:separate.then_some(hv)};
  let mount=|volume,id| Mount{volume,view_generation:serial(1),mount_generation:serial(id)};
  let view=View{root:mount(root,3),home:if separate{HomeLocation::Mounted(mount(hv,4))}else{HomeLocation::InRoot}};
  let binding=Binding{view,service:serial(5),terminal:serial(6),tick_hz:NonZeroU32::new(100).unwrap()};
  let claim=serial(7);
  let identity=Identity{uid:1000,gid:1000,extra:[0;7],umask:0o077,children:false};
  let account=Account{attrs:CATALOGUE,name:Name::parse(b"x").unwrap(),claim,revision:serial(8),identity,home:Home{claim,attrs:DIRECTORY}};
  let password=PasswordRef{attrs:CATALOGUE,owner_claim:claim,revision:serial(9)};
  let request=Request{service:binding.service,sequence:serial(10)};
  let challenge=Challenge{request,account,password,deadline:3100};
  let a=Snapshot{binding,inventory:serial(2),lease:serial(11),challenge,phase}; let b=a;
  let mut ids=[0;64]; ids[..16].fill(1); ids[16..32].fill(2);
  if separate{ids[32..48].fill(3);ids[48..].fill(4);}
  let mut s=[0u8;120]; s[..5].copy_from_slice(b"MFAC\x01");s[5]=1+u8::from(separate);s[6]=1;s[8]=7;
  s[16..20].copy_from_slice(&1000u32.to_le_bytes());s[20..24].copy_from_slice(&1000u32.to_le_bytes());
  s[24..26].copy_from_slice(&0o700u16.to_le_bytes());s[32..96].copy_from_slice(&ids);s[96]=b'x';
  let mut h=[0u8;136];
  h[..7].copy_from_slice(b"MLPV\x01\x01\x01"); h[7]=s[5];
  h[8..12].copy_from_slice(&600_000u32.to_le_bytes()); h[12..14].copy_from_slice(&[16,32]);
  h[16]=7; h[24]=8; h[32]=9; h[40..48].copy_from_slice(&s[16..24]); h[48]=b'x'; h[72..].copy_from_slice(&ids);
  let r=Read{view:1,inventory:2,root:3,home:if separate{4}else{0},ids:&ids,seed:&s,header:&h};
  let ok=|p:&Read<'_>|consistent(d,Some(&a),Some(&b),100,3099,Some(p));
  t!(ok(&r));t!(!consistent(d,None,Some(&b),100,100,Some(&r)));
  t!(!consistent(d,Some(&a),None,100,100,Some(&r)));t!(!consistent(d,Some(&a),Some(&b),100,100,None));
  t!(!consistent(d,Some(&a),Some(&a),100,100,Some(&r)));
  for (start,end,want) in [(99,100,false),(100,100,true),(101,100,false),(100,3100,false),(100,u64::MAX,false)]{
   t!(consistent(d,Some(&a),Some(&b),start,end,Some(&r))==want);
  }
  t!(!ok(&Read{view:2,..r})); t!(!ok(&Read{inventory:1,..r}));
  t!(!ok(&Read{root:4,..r})); t!(!ok(&Read{home:3,..r}));
  for i in 0..64{let mut x=ids;x[i]^=1;t!(!ok(&Read{ids:&x,..r}));}
  for i in 0..120{let mut x=s;x[i]^=1;t!(!ok(&Read{seed:&x,..r}));}
  for i in 0..136{let mut x=h;x[i]^=1;t!(!ok(&Read{header:&x,..r}));}
  macro_rules! changed { ($($field:ident).+, $v:expr) => {{let mut z=b; z.$($field).+ = $v; t!(!consistent(d,Some(&a),Some(&z),100,101,Some(&r)));}} }
  changed!(lease,serial(12));changed!(inventory,serial(12));changed!(binding.terminal,serial(12));
  changed!(binding.service,serial(12));changed!(challenge.request.sequence,serial(12));
  changed!(challenge.deadline,3099);changed!(challenge.account.identity.children,true);
  changed!(challenge.account.revision,serial(12));changed!(challenge.password.revision,serial(12));
  changed!(phase,if phase==Pending::Submitted{Pending::Drawn}else{Pending::Submitted});
  macro_rules! invalid { ($($field:ident).+, $v:expr) => {{let mut z=b; z.$($field).+ = $v;let y=z;t!(!consistent(d,Some(&z),Some(&y),100,101,Some(&r)));}} }
  invalid!(challenge.deadline,u64::MAX);invalid!(challenge.request.service,serial(12));
  invalid!(challenge.password.owner_claim,serial(12));invalid!(challenge.account.home.attrs.mode,0o755);
  invalid!(binding.view.home,HomeLocation::Unavailable);
 }}
 assert_eq!(count,1396);println!("A/B submitted/drawn pure comparisons={count}");
}
