mod native_values { pub mod wire { pub const TIMEOUT:u32=11; } }
// Host-only adapters around unmodified installed_mount_trace.rs.
mod trace {
    include!(concat!(env!("SRC"),"/src/kernel/installed_mount_trace.rs"));
    use std::cell::Cell;
    thread_local! {
        static QA_SLOT: Cell<Turn> = const { Cell::new(Turn::Untracked) };
        static HAND: Cell<Turn> = const { Cell::new(Turn::Missing) };
    }
    #[no_mangle] pub extern "C" fn qa_clock(now:u64) { clock(now); }
    #[no_mangle] pub extern "C" fn qa_queue(bind:bool, now:u64, end:u64) {
        admit(bind,now,end);
        QA_SLOT.set(queued());
    }
    #[no_mangle] pub extern "C" fn qa_turn() { HAND.set(take_turn()); }
    #[no_mangle] pub extern "C" fn qa_other() { another(); }
    #[no_mangle] pub extern "C" fn qa_first(now:u64) -> u32 {
        let mut t = QA_SLOT.get();
        t.select(HAND.get());
        checking();
        let mut live = t;
        live.pending(now);
        checked(now,t);
        QA_SLOT.set(live);
        u32::from(ROUTE.load(Relaxed))*10000 + u32::from(SPENT.load(Relaxed))*1000 +
        u32::from(POST.load(Relaxed))*100 + u32::from(TO_TURN.load(Relaxed))*10 +
        u32::from(TO_CHECK.load(Relaxed))
    }
    #[no_mangle] pub extern "C" fn qa_mock_bind_end(now:u64) {
        os_installed_mount_sample_v1(0,true,now);
        checking();
        checked(now,QA_SLOT.get());
        returned(0);
    }
}
