
// Private host input only. No publish, registry, tickets, credentials, tasks or media authority.
unsafe extern "C" {
    fn host_root(k:*const c_char,n:u32,s:*mut u32,r:*mut super::Report)->u32;
    fn host_home(k:*const c_char,n:u32,id:*const [u8;16],s:*mut u32,r:*mut super::Report)->u32;
    fn host_ro(l:*const Location)->bool;
    fn host_visit(k:*const c_char,n:u32,r:*const Request)->i32;
    fn os_disk_installed_inventory_v1(inv:*mut Inventory)->bool;
    fn fixture_begin(fault:u32,pos:u32);
    fn fixture_finish(mode:u32,scans:u32)->u32;
    fn fixture_failed();
}
#[no_mangle]
pub unsafe extern "C" fn check_sample(record:*const [u8;SIZE],seals:*mut [Seal;2],mode:u32){
    let item = Deployment::decode(&*record).unwrap();
    let mut inventory=Inventory::default();
    assert!(os_disk_installed_inventory_v1(&mut inventory));
    let inspect=Probes::v2(Some(host_root),Some(host_home)).unwrap();
    let root=super::locate(&item.root.into(),&inventory,inspect.root).expect("fixture ROOT");
    let home=if let Some(h)=item.home{
        super::locate(&h.into(),&inventory,inspect.home).expect("fixture HOME")
    }else{Location::default()};
    let selected=Candidates{root,home};
    let generation=storage::Generation::issue(&mut 0,item.home.is_some()).unwrap();
    let m=Mounted{generation,record:*record,item,selected,inventory,observe:os_disk_installed_inventory_v1,
                  inspect,read_only:host_ro,visit:host_visit};
    let seals=&mut *seals;
    assert!(m.check_both(seals,CONFIRM));
    let scans=if item.home.is_some(){20}else{11};
    let mut commands=0;
    for index in 0..4{
        fixture_begin(0,0);
        assert!(m.check_storage(seals));
        let now=fixture_finish(if index>0{3}else{mode},scans);
        if index==0{commands=now;}else{assert_eq!(now,commands);}
    }
    assert_eq!(commands,match (item.home.is_some(),mode==1){
        (false,false)=>86+263,(true,false)=>157+263+261,
        (false,true)=>86+33,(true,true)=>157+33+33,
    });
    if mode==1{
        for (fault,position) in [(1,0),(2,0),(4,0),(5,0),(6,0),(7,0),(8,commands)].into_iter()
            .chain((0..8).map(|i|(3,i))){
            fixture_begin(fault,position);
            assert!(!m.check_storage(seals),"accepted fault {fault} position {position}");
            fixture_failed();
        }
        println!("15 sample failures rejected: short completion, status, device swap, DMA, post-GPT x2, tail, 8 page offsets");
    }
}
