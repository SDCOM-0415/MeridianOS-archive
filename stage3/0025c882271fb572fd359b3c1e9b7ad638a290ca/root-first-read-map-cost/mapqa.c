/* Isolated x86-64 staging only. The real two ELFs are immutable bytes.
 * No service entry, authority, thread publication, root, disk or shell. */
#include <os/boot.h>
#include <os/interrupts.h>
#include <os/log.h>
#include <os/memory.h>
#include <os/pci.h>
#include <os/scheduler.h>
#include <os/user_space.h>
#include "slab.h"
#include "mapqa-input.h"

#if !OS_EARLY_ELF || OS_EARLY_RUN || OS_NATIVE_GATE || OS_PROCESS_TASKS
#error Requires staging-only boot
#endif
extern _Noreturn void os_arch_halt(void);
static uint8_t cookies[2];
static struct os_user_space_v1 handles[2];
static struct os_user_space_info_v1 expected[2];

/* One live() on the resident, already-published, mount-only path:
 * parent and inspect's 3 resident samples, mapped, current's 2 held().
 * This replays just the map mix; there are NO such live tasks here. */
#define LIVE 0,0,0,0,1,0,1
static const uint8_t order[] = { 1, LIVE, LIVE, LIVE, 1 };
_Static_assert(sizeof order == 23, "expected 8+15");
static inline uint64_t counter(void) {
    uint32_t lo,hi;
    __asm__ volatile("lfence; rdtsc; lfence" : "=a"(lo), "=d"(hi) :: "memory");
    return ((uint64_t)hi << 32) | lo;
}
struct elapsed { uint64_t ticks, tsc; };
static struct elapsed measure(unsigned start, unsigned count, unsigned repeats) {
    const uint64_t t0 = os_ticks(), c0 = counter();
    for (unsigned r = 0; r < repeats; ++r)
        for (unsigned j = start; j < start + count; ++j) {
            const unsigned i = order[j];
            const struct os_user_space_info_v1 x = os_user_space_query_v1(handles[i]);
            const struct os_user_space_info_v1 *e = &expected[i];
            if (!x.root || x.root != e->root || x.entry != e->entry ||
                x.stack_top != e->stack_top || x.image_pages != e->image_pages ||
                x.stack_pages != e->stack_pages || x.table_pages != e->table_pages ||
                x.loads != e->loads) os_panic("MAPQA: query failed");
        }
    const uint64_t c1 = counter(), t1 = os_ticks();
    if (t1 < t0 || c1 <= c0) os_panic("MAPQA: clock error");
    return (struct elapsed){t1-t0, c1-c0};
}
static void report(unsigned r, unsigned batch, unsigned n, struct elapsed v) {
    os_log("MAPQA: r="); os_log_uint(r); os_log(" batch="); os_log_uint(batch);
    os_log(" n="); os_log_uint(n); os_log(" ticks="); os_log_uint(v.ticks);
    os_log(" tsc="); os_log_uint(v.tsc); os_log("\n");
}
static void stage(unsigned i, const uint8_t *data, size_t size) {
    struct os_user_space_result_v1 h = os_user_space_create_v1(&cookies[i], data, size);
    if (h.status || !h.space.token || h.space.owner != &cookies[i]) os_panic("MAPQA: staging failed");
    handles[i] = h.space;
    struct os_user_space_info_v1 e = os_user_space_query_v1(h.space);
    if (!e.root || !e.entry || !e.stack_top || e.image_pages != 3-i ||
        e.stack_pages != 4 || e.table_pages != 5 || e.loads != 2)
        os_panic("MAPQA: unexpected layout");
    expected[i] = e;
    os_log(i ? "MAPQA: mountd" : "MAPQA: init"); os_log(" inert image=");
    os_log_uint(e.image_pages); os_log(" stack="); os_log_uint(e.stack_pages);
    os_log(" tables="); os_log_uint(e.table_pages); os_log(" loads="); os_log_uint(e.loads); os_log("\n");
}
_Noreturn void os_kernel_main(const struct os_boot_info *info) {
    const char *error = os_boot_validate_v1(info);
    if (error) os_panic(error);
    os_serial_init(&info->serial);
    os_interrupts_prepare();
    os_log_screen_init(&info->framebuffer);
    os_log("Meridian OS | x86-64 | MAPQA staging only\n");
    os_log(info->firmware == OS_FIRMWARE_BIOS ?
        "BIOS: long mode handoff complete\n" : "UEFI: ExitBootServices complete\n");
    if (!os_memory_init(info) || !os_paging_init(info) || !os_memory_test()) os_panic("MAPQA: memory");
    os_slab_end_boot_v1();
    os_interrupts_init();
    if (!os_pci_inventory_init_v1()->cached) os_panic("MAPQA: inventory");
    os_pci_init_extended_v1(info);
    os_scheduler_init();
    const uint64_t free_pages = os_pages_free();
    stage(0, init_blob, sizeof init_blob);
    stage(1, mountd_blob, sizeof mountd_blob);
    if (expected[0].root == expected[1].root || handles[0].token == handles[1].token ||
        os_pages_free() + 23 != free_pages) os_panic("MAPQA: unexpected frame accounting");
    os_log("MAPQA: PIT Hz="); os_log_uint(OS_TICKS_PER_SECOND);
    os_log(" pre=5I+3W post=10I+5W; TSC relative only\n");
    struct elapsed sum[4][3];
    uint64_t total = 0;
    for (unsigned r=0; r<4; ++r) {
        const unsigned batch = r ? 32 : 1;
        sum[r][0] = measure(0,8,batch);
        sum[r][1] = measure(8,15,batch);
        sum[r][2] = measure(0,23,batch);
        for (unsigned i=0; i<3; ++i) total += sum[r][i].ticks;
    }
    for (unsigned r=0; r<4; ++r) {
        report(r,r?32:1,8,sum[r][0]);
        report(r,r?32:1,15,sum[r][1]);
        report(r,r?32:1,23,sum[r][2]);
    }
    if (!total) os_panic("MAPQA: PIT not observed");
    if (!os_user_space_destroy_v1(handles[1]) || !os_user_space_destroy_v1(handles[0]) ||
        os_pages_free() != free_pages || os_user_space_query_v1(handles[0]).root ||
        os_user_space_query_v1(handles[1]).root) os_panic("MAPQA: reclaim failed");
    os_log("MAPQA: 4462 timed queries; 23 frames reclaimed; no execution or disk\n");
    os_log("MAPQA: PASS\n");
    os_arch_halt();
}
