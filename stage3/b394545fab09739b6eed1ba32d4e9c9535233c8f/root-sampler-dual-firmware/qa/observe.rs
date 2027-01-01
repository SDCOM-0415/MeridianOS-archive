// Isolated read-only QEMU sample. One local view on the boot CPU, no public
// namespace, no admission, no process, no user inputs and no persistence.
#[cfg(any(os_installed_authority,os_installed_broker,os_installed_login_files))]
compile_error!("read-only QA is not a deployment path");

#[unsafe(no_mangle)]
pub unsafe extern "C" fn qa_observe(
    record: *const [u8; SIZE], observe: Observe, inspect: Inspect, home: InspectHome,
    read_only: ReadOnly, visit: Visit, times: *mut [u64; 6],
) -> u32 {
    extern "C" { fn os_ticks() -> u64; fn qa_count() -> u64; }
    exclusive(10, |s| {
        if s.attempted || s.mounted.is_some() { return 10; }
        s.attempted = true;
        let record = unsafe { *record };
        let Some(item) = Deployment::decode(&record) else { return 10; };
        let Some(inspect) = Probes::v2(Some(inspect),Some(home)) else { return 10; };
        let mut inventory = Inventory::default();
        if !unsafe { observe(&mut inventory) } { return 11; }
        if inventory.count != 1 || inventory.total != 1 + u32::from(item.home.is_some()) ||
            inventory.shown != inventory.total || inventory.disks[0].sectors != 131072 { return 12; }
        let Some(root) = super::locate(&item.root.into(), &inventory, inspect.root) else { return 13; };
        let home = match item.home {
            None => Location::default(),
            Some(v) => match super::locate(&v.into(), &inventory, inspect.home) {
                Some(h) => h, None => return 14,
            },
        };
        let selected = Candidates { root,home };
        let Some(generation) = storage::Generation::issue(&mut s.last, item.home.is_some()) else { return 15; };
        let view = Mounted { generation,record,item,selected,inventory,observe,inspect,read_only,visit };
        if !view.stable() { return 16; }
        if !view.check_both(&mut s.seals,PREPARE) { return 17; }
        if !view.check_both(&mut s.seals,CONFIRM) || !view.stable() { return 18; }
        let images = IMAGES.0.get();
        let report = unsafe { view.programs(&mut s.seals, &mut *images) };
        unsafe { images.write_bytes(0,1); }
        if !report.as_ref().is_some_and(programs::Report::all_paired) { return 19; }
        let n0=unsafe { qa_count() };
        let t0=unsafe { os_ticks() };
        if !view.check_storage(&mut s.seals) { return 20; }
        let t1=unsafe { os_ticks() };
        let n1=unsafe { qa_count() };
        if !view.check_storage(&mut s.seals) { return 21; }
        let t2=unsafe { os_ticks() };
        let n2=unsafe { qa_count() };
        if t0>t1 || t1>t2 || n0>=n1 || n1>=n2 { return 22; }
        unsafe { times.write([t0,t1,t2,n0,n1,n2]); }
        0
    })
}
