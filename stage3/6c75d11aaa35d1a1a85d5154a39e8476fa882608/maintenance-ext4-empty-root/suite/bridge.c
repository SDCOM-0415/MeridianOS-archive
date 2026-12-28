/* Host-only loan of the two ext4 members of the inert 192 MiB layout-B
 * maintenance file. Tests the real inspect callback and its final gate.
 * No mount, registration, task, write function or deployment record. */
#include "src/kernel/module_services.c"
#include <assert.h>
#include <string.h>

static const struct os_partition_view_v1 *given;
static enum os_partuuid_status_v1 post;
static enum os_partuuid_status_v1 lend(const char *name, uint32_t n,
        os_partition_visit_v1 visit, void *ctx) {
    (void)name;
    assert(n == 36 && given && visit && ctx);
    visit(given,ctx);
    return post;
}
uint32_t via_catalog(const struct os_partition_view_v1 *view, uint32_t after, uint32_t *fs,
                     struct os_ext4_report_v1 *out) {
    assert(!given && !probe_storage);
    given=view;
    const struct storage_module_v1 temp={.inspect=lend};
    probe_storage=&temp;
    post=after ? OS_PARTUUID_INCOMPLETE : OS_PARTUUID_OK;
    enum os_ext4_status_v1 status=OS_EXT4_INVALID;
    enum os_partuuid_status_v1 result=inspect_ext4("00000000-0000-0000-0000-000000000001",36,&status,out);
    *fs=(uint32_t)status;
    given=NULL;
    probe_storage=NULL;
    if (after) assert(result==OS_PARTUUID_INCOMPLETE && status==OS_EXT4_IO);
    else assert(result==OS_PARTUUID_OK);
    return (uint32_t)result;
}
