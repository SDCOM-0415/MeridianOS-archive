// Metadata projection only: no Deployment, record, image, filesystem or
// credentials are constructed. Only the indicated source slices are imported.
#[cfg(test)]
mod roles {
    use super::directory_contract::{accepts, entries};
    use core::{ffi::c_char, mem, ptr, sync::atomic::{AtomicUsize, Ordering::SeqCst}};
    #[derive(Clone, Copy, Default)]
    struct Identity { partuuid: Guid, fs_uuid: Guid }
    struct Expected { root: Identity, home: Identity, layout: u64 }
    struct Ids { root: Identity, home: Option<Identity> }
    type Deployment = Ids; // Private type name required by the unmodified matches_selection slice.
    type ReadOnly = unsafe extern "C" fn(*const Location) -> bool;
    struct Mounted { inventory: Inventory, selected: Candidates, inspect: Probes,
                     observe: Observe, read_only: ReadOnly, item: Ids }

    /*LOCATOR*/
    impl Mounted {
        /*RECHECK*/
    }

    // Opaque all-test markers. They never reach any storage or deployment API.
    const ROOT: Identity = Identity { partuuid: [1; 16], fs_uuid: [2; 16] };
    const HOME: Identity = Identity { partuuid: [3; 16], fs_uuid: [4; 16] };
    const EMPTY_HOME: usize = 1;
    const EMPTY_ROOT: usize = 2;
    const BAD_OWNER: usize = 4;
    const BAD_GROUP: usize = 8;
    const BAD_MODE: usize = 16;
    const WRONG_UUID: usize = 32;
    const FS_IO: usize = 64;
    const OUTER_IO: usize = 128;
    const BAD_LENGTH: usize = 256;
    const CHANGED: usize = 512;
    const RW_HOME: usize = 1024;
    const RW_ROOT: usize = 2048;
    const BAD_CRC: usize = 4096;
    const DUPLICATE: usize = 8192;
    const WRONG_PART: usize = 16384;
    static FLAGS: AtomicUsize = AtomicUsize::new(0);
    static R: AtomicUsize = AtomicUsize::new(0);
    static H: AtomicUsize = AtomicUsize::new(0);
    static O: AtomicUsize = AtomicUsize::new(0);
    fn set(f: usize) {
        FLAGS.store(f, SeqCst);
        for x in [&R, &H, &O] { x.store(0, SeqCst); }
    }
    fn enabled(mask: usize) -> bool { FLAGS.load(SeqCst) & mask != 0 }

    fn inventory() -> Inventory {
        let mut scan = Inventory { total: 2, shown: 2, count: 1, ..Inventory::default() };
        scan.transport[0] = 1;
        scan.disk_ids[0] = [9; 16];
        scan.disks[0] = Drive { identity: 1, sectors: 200, transport: 1, ..Drive::default() };
        for (i, part) in [ROOT, HOME].iter().enumerate() {
            scan.rows[i] = Partition { first: 20 + i as u64 * 80, sectors: 80, ordinal: 1,
                number: i as u32 + 1, id: part.partuuid, ..Partition::default() };
        }
        if enabled(DUPLICATE) {
            scan.total = 3; scan.shown = 3; scan.rows[2] = scan.rows[1];
        }
        if enabled(WRONG_PART) { scan.rows[1].id = [5; 16]; }
        scan
    }
    unsafe extern "C" fn observe(out: *mut Inventory) -> bool {
        let mut scan = inventory();
        if O.fetch_add(1, SeqCst) > 0 && enabled(CHANGED) { scan.disks[0].epoch += 1; }
        out.write(scan);
        true
    }
    unsafe extern "C" fn read_only(location: *const Location) -> bool {
        !enabled(if (*location).partition.id == ROOT.partuuid { RW_ROOT } else { RW_HOME })
    }
    // Stub providers represent ONLY the role boundary. They call the actual
    // directory parser but not C services, begin(), anchors(), or any volume.
    unsafe extern "C" fn regular(text: *const c_char, len: u32, status: *mut u32, out: *mut Report) -> u32 {
        R.fetch_add(1, SeqCst);
        if len != 36 { return 1; }
        let k = &*text.cast::<[u8; 36]>();
        let (id, mask) = if k == &key(&ROOT.partuuid) { (ROOT, EMPTY_ROOT) }
            else if k == &key(&HOME.partuuid) { (HOME, EMPTY_HOME) }
            else { return 1; };
        status.write(u32::from(!accepts(&entries(!enabled(mask)), 2, false)));
        out.write(Report { uuid: id.fs_uuid, blocks: 8, mode: 0o755, ..Report::default() });
        0
    }
    unsafe extern "C" fn independent(text: *const c_char, len: u32, expected: *const Guid,
                                     status: *mut u32, out: *mut Report) -> u32 {
        H.fetch_add(1, SeqCst);
        if len != 36 || *text.cast::<[u8; 36]>() != key(&HOME.partuuid) ||
            *expected != HOME.fs_uuid { return 1; }
        let mut block = entries(!enabled(EMPTY_HOME));
        if enabled(BAD_CRC) { block[4095] ^= 8; }
        status.write(u32::from(enabled(FS_IO) || !accepts(&block, 2, true)));
        out.write(Report {
            uuid: if enabled(WRONG_UUID) { ROOT.fs_uuid } else { HOME.fs_uuid },
            blocks: if enabled(BAD_LENGTH) { 11 } else { 8 },
            mode: if enabled(BAD_MODE) { 0o775 } else { 0o755 },
            uid: u32::from(enabled(BAD_OWNER)), gid: u32::from(enabled(BAD_GROUP)),
        });
        u32::from(enabled(OUTER_IO))
    }

    fn choose(layout: u64, probes: Option<Probes>, flags: usize) -> Option<Candidates> {
        set(flags);
        let input = Expected { root: ROOT, home: HOME, layout };
        let mut out = Candidates::default();
        out.root.disk.identity = 9;
        out.home.disk.identity = 9;
        if unsafe { select(&input, Some(observe), probes, &mut out) }.is_null() { Some(out) }
        else {
            assert!(out.root == Location::default() && out.home == Location::default());
            None
        }
    }

    #[test]
    fn independent_role_only_no_fallback_and_stale_observations() {
        let v1 = Probes::v1(Some(regular));
        let v2 = Probes::v2(Some(regular), Some(independent));
        let mut cases = 0;
        for missing in [Probes::v1(None), Probes::v2(None,None),
                        Probes::v2(None,Some(independent)), Probes::v2(Some(regular),None)] {
            for layout in [1,2] {
                assert!(choose(layout,missing,0).is_none());
                assert_eq!(O.load(SeqCst),0); cases += 1;
            }
        }
        for (new, providers) in [(false,v1), (true,v2)] {
            for layout in [0,1,2,3] {
                for flags in [0,EMPTY_HOME,EMPTY_ROOT,EMPTY_ROOT|EMPTY_HOME] {
                    let result = choose(layout,providers,flags);
                    let ok = flags & EMPTY_ROOT == 0 &&
                        (layout == 1 || (layout == 2 && (new || flags & EMPTY_HOME == 0)));
                    assert_eq!(result.is_some(),ok);
                    let second = layout == 2 && flags & EMPTY_ROOT == 0;
                    assert_eq!(H.load(SeqCst),usize::from(new && second));
                    assert_eq!(R.load(SeqCst),1 + usize::from(!new && second));
                    cases += 1;
                }
            }
        }
        let faults = [BAD_OWNER,BAD_GROUP,BAD_MODE,WRONG_UUID,FS_IO,OUTER_IO,
                      BAD_LENGTH,CHANGED,BAD_CRC,DUPLICATE,WRONG_PART];
        for flags in [0,EMPTY_HOME] {
            for fault in faults {
                assert!(choose(2,v2,flags|fault).is_none());
                assert_eq!(R.load(SeqCst),1); // no retry through the usual provider
                assert_eq!(H.load(SeqCst),usize::from(!matches!(fault,DUPLICATE|WRONG_PART)));
                cases += 1;
            }
            let selected = choose(2,v2,flags).expect("B selection");
            let view = Mounted { inventory: inventory(), selected, inspect: v2.unwrap(), observe,
                read_only, item: Ids {root: ROOT, home: Some(HOME)} };
            for fault in [0,BAD_OWNER,BAD_GROUP,BAD_MODE,WRONG_UUID,FS_IO,OUTER_IO,
                          BAD_LENGTH,BAD_CRC,EMPTY_ROOT] {
                set(flags);
                assert!(matches_selection(&view.inventory,view.inspect,&view.item,&view.selected));
                FLAGS.store(flags|fault, SeqCst);
                assert_eq!(matches_selection(&view.inventory,view.inspect,&view.item,&view.selected),fault==0);
                assert_eq!(view.recheck(&mut Inventory::default()),fault==0);
                cases += 1;
            }
            for fault in [CHANGED,RW_ROOT,RW_HOME,DUPLICATE,WRONG_PART] {
                set(flags);
                assert!(view.recheck(&mut Inventory::default()));
                FLAGS.store(flags|fault, SeqCst);
                assert!(!view.recheck(&mut Inventory::default())); cases += 1;
            }
            let mut stale = inventory();
            stale.disks[0].epoch += 1;
            set(flags);
            assert!(!matches_selection(&stale,view.inspect,&view.item,&view.selected)); cases += 1;
        }
        assert_eq!(cases,94);
    }
}
