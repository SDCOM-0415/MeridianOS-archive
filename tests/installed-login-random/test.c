/* Host-only: real deployment registration, RNG, idle console and process
 * book. No disk access, no login issuer, input, user or credential.
 * The scheduler models only context/guard boundaries. */
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "src/kernel/module_services.c"

static int depth, console = 1, fail;
static unsigned draws, seeds, cleared, commits, probes;
static const char no_media[] = "host stops before any volume";

bool os_scheduler_service_context_v1(void) { return console && depth == 0; }
uint64_t os_thread_current_v1(void) { return console ? 1 : 2; }
bool os_thread_can_park_v1(void) { return depth == 1; }
bool os_preempt_disable_v1(void) { depth++; return true; }
bool os_preempt_enable_v1(void) { assert(depth); depth--; return true; }
_Noreturn void unexpected(void) { abort(); }
_Noreturn void os_panic(const char *reason) { (void)reason; abort(); }
uint64_t os_ticks(void) { return 1; }
bool os_scheduler_process_live_v1(uint64_t task) { (void)task; return false; }
bool os_installed_storage_committed_v1(struct os_storage_epoch_v1 e) {
    (void)e; assert(depth == 1); commits++; return false;
}
struct os_storage_mounts_v1 os_installed_storage_mounts_v1(struct os_storage_epoch_v1 e) {
    (void)e; return (struct os_storage_mounts_v1){0};
}

const char *os_installed_select_v2(const struct os_installed_expect_v1 *expected,
    bool (*inventory)(struct os_installed_inventory_v1 *),
    os_installed_inspect_root_v1 inspect, os_installed_inspect_home_v1 home,
    struct os_installed_candidates_v1 *out) {
    assert(expected && inventory && inspect && home && out);
    ++probes; return no_media;
}

/* Only failure can be injected. No success status or word is supplied. */
extern enum os_random_status_v1 __real_os_arch_seed_batch_v1(uint64_t *, size_t);
enum os_random_status_v1 __wrap_os_arch_seed_batch_v1(uint64_t *p, size_t n) {
    assert(os_scheduler_service_context_v1());
    ++seeds;
    assert(n == 5 || n == 7);
    if (fail) return (enum os_random_status_v1)fail;
    return __real_os_arch_seed_batch_v1(p, n);
}
extern void __real_os_drbg_clear_v1(void);
void __wrap_os_drbg_clear_v1(void) { ++cleared; __real_os_drbg_clear_v1(); }
extern void __real_os_drbg_generate_v1(void *, size_t);
void __wrap_os_drbg_generate_v1(void *p, size_t n) {
    assert(os_scheduler_service_context_v1());
    ++draws; __real_os_drbg_generate_v1(p,n);
}

static void reject(const struct os_console_binding_v1 *b) {
    uint8_t box[18], zero[16] = {0};
    memset(box, 0x5a, sizeof box);
    assert(!os_console_login_random_v1(b, box+1));
    assert(!memcmp(box+1, zero, 16) && box[0] == 0x5a && box[17] == 0x5a);
    assert(!os_console_login_random_v1(b, NULL));
    assert(!os_console_consume_draw_v1(b));
    assert(!os_installed_borrow_login_random_v1(b, box+1));
    assert(!memcmp(box+1, zero, 16));
}

int main(int argc, char **argv) {
    assert(argc == 2);
    int mode = atoi(argv[1]);
    assert(mode>=0 && mode<=3);
    fail = mode;
    struct os_console_binding_v1 b = {0};
    struct os_installed_expect_v1 e = {0};
    struct os_installed_candidates_v1 c = {0};
    reject(NULL); reject(&b);
    assert(!seeds && !draws);
    assert(os_installed_discover_v1(&e,&c) == no_media);
    assert(os_module_active_v1(OS_MOD_PTY) && os_module_active_v1(OS_MOD_STORAGE) &&
           os_module_active_v1(OS_MOD_EXT4_PROBE) && os_module_active_v1(OS_MOD_VFS));
    assert(!os_module_active_v1(OS_MOD_RANDOM) && !os_module_active_v1(OS_MOD_TTY));
    assert(probes==1 && seeds==1 && !draws && !depth);
    bool active = os_module_active_v1(LOGIN_RANDOM);
    if (fail) assert(!active);
    if (!active) assert(os_random_status_v1()==OS_RANDOM_STOPPED && cleared>=1);
    else assert(os_random_status_v1() == OS_RANDOM_READY);
    for (unsigned ctx=0;ctx<3;ctx++) {
        console = ctx != 1;
        depth = ctx == 2;
        for (unsigned i=0;i<=sizeof b;i++) {
            memset(&b,0,sizeof b);
            if(i) memset(&b,0xa5,i);
            reject(&b);
            assert(depth == (int)(ctx==2));
        }
    }
    depth=0;console=1;
    assert(!draws && seeds==1 && commits>0);
    if (active) {
        struct os_module_ref_v1 ref;
        assert(os_module_acquire_v1(LOGIN_RANDOM,1,sizeof login_random,&ref)==OS_MODULE_OK);
        assert(ref.iface == &login_random.abi);
        assert(os_module_stop_v1(LOGIN_RANDOM)==OS_MODULE_BUSY);
        assert(os_module_release_v1(ref.token)==OS_MODULE_OK && os_module_release_v1(ref.token)==OS_MODULE_INVALID);
        assert(os_module_stop_v1(LOGIN_RANDOM)==OS_MODULE_OK);
        assert(!os_module_active_v1(LOGIN_RANDOM) && os_random_status_v1()==OS_RANDOM_STOPPED);
        assert(cleared>=1);
        reject(&b);
    }
    printf("catalog mode=%d active=%u required=3 pty=1 generic=0 unregistered=915 draws=%u seed_calls=%u clears=%u\n",
           mode,(unsigned)active,draws,seeds,cleared);
    assert(draws==0);
}
