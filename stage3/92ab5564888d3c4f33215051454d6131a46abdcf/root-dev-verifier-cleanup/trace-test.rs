#[path="dev_trace.rs"]
mod demo;
use demo::Event::{self,*};
extern "C" { fn os_installed_dev_login_outcome_v1()->u32; }
fn get()->u32{unsafe{os_installed_dev_login_outcome_v1()}}
fn main() {
    let case=std::env::args().nth(1).unwrap();
    let (seq,want):(&[Event],u32)=match case.as_str(){
        "empty"=>(&[],0), "checked"=>(&[Checked],0), "refused-before-worker"=>(&[Refused,Drained],0),
        "denied-only"=>(&[Denied],0), "checked-no-policy"=>(&[Checked,Drained],0),
        "policy-no-cleanup"=>(&[Checked,Refused],0),
        "proper-checked"=>(&[Checked,Refused,Drained],1),
        "proper-denied"=>(&[Denied,Drained],2),
        "wrong-sequence"=>(&[Checked,Denied,Drained],0),
        "repeat-after-complete"=>(&[Denied,Drained,Checked,Refused,Drained],2),
        _=>panic!()
    };
    assert_eq!(get(),0);for e in seq{demo::observe(*e);}
    assert_eq!(get(),want);
    assert_eq!(get(),0);
    if want!=0 {for e in [Checked,Refused,Drained]{demo::observe(e)};assert_eq!(get(),0);}
    println!("{case}: passed");
}
