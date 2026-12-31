/* Host-only C adapters. The production reader.c itself, not its contract,
 * is linked. Nothing below is linked into the COFF binary or booted. */
#include <assert.h>
#include <stdlib.h>
#include <os/installed_selection.h>
#include <os/module_services.h>
#include <os/scheduler.h>
#include "installed_login_files.h"

static unsigned fail, checked, stop, reset;
static bool held;
extern bool host_supply(struct os_login_files_v1 *);
void host_setup(unsigned n) {
    assert(!held);
    fail = n; checked = stop = reset = 0;
}
void host_done(void) {
    const unsigned retired = fail == 8 || fail == 9;
    assert(!held && stop == retired && reset == retired);
}
bool os_scheduler_service_context_v1(void) { return fail != 1; }
bool os_process_boot_login_eligible_v1(struct os_storage_epoch_v1 epoch) {
    assert(epoch.view && epoch.inventory);
    checked++;
    return fail != 2 && !(fail == 3 && checked == 2);
}
int32_t os_vfs_open_installed_v1(uint64_t a, uint32_t b, const char *c,
                                 uint32_t d, struct os_vfs_opened_v1 *e) {
    (void)a; (void)b; (void)c; (void)d; (void)e; abort();
}
int os_module_acquire_v1(uint32_t id, uint32_t v, uint32_t n, struct os_module_ref_v1 *out) {
    const unsigned size = offsetof(struct os_vfs_module_v1, write_file_path);
    assert(!held && id == OS_MOD_VFS && v == OS_MODULE_ABI_V1 && n == size && out);
    if (fail == 4) return -1;
    static struct os_vfs_module_v1 table;
    table.abi.size = fail == 5 ? size + 1 : size;
    table.open_path = fail == 6 ? NULL : os_vfs_open_installed_v1;
    *out = (struct os_module_ref_v1){&table.abi, 23};
    held = true;
    return 0;
}
bool os_installed_load_login_v1(struct os_storage_epoch_v1 epoch, struct os_login_files_v1 *out) {
    assert(held && epoch.view == 1 && epoch.inventory == 2 && out);
    return host_supply(out) && fail != 7;
}
int os_module_release_v1(uint64_t token) {
    assert(held && token == 23); held = false;
    return fail == 8 ? -1 : 0;
}
struct os_storage_epoch_v1 os_installed_storage_epoch_v1(void) {
    return (struct os_storage_epoch_v1){fail == 9 ? 0 : 1, 2};
}
void os_installed_stop_v1(void) { ++stop; }
void os_vfs_reset_v1(void) { ++reset; }

#ifdef OBSERVE_IN_KDF
/* Fault injection at a real vendor copy while the PBKDF2 call is on-stack.
 * The source, destination and length of each copy are unchanged. */
#include <string.h>
static unsigned arm;
extern void host_revoke(void);
void observe_next_kdf(void) { assert(!arm); arm = 19; }
void *observed_copy(void *restrict dst, const void *restrict src, size_t count) {
    if (arm && !--arm) host_revoke();
    return memcpy(dst, src, count);
}
#endif
