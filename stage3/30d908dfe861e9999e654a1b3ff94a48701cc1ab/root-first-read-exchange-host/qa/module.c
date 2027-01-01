#if !defined(__linux__) || !defined(__x86_64__) || !defined(QA_EXCHANGE)
#error "host test only"
#endif
#include <os/module_services.h>
#include <stddef.h>
#include <assert.h>
extern unsigned qa_module_event(unsigned event);
static int held;
int32_t os_vfs_open_installed_v1(uint64_t owner,uint32_t backend,const char *path,uint32_t len,
                                 struct os_vfs_opened_v1 *out) {
    (void)owner;(void)backend;(void)path;(void)len;(void)out;
    __builtin_trap();
}
static const struct os_vfs_module_v1 vfs={
    .abi.version=OS_MODULE_ABI_V1,.abi.size=offsetof(struct os_vfs_module_v1,write_file_path),.open_path=os_vfs_open_installed_v1};
int os_module_acquire_v1(uint32_t id,uint32_t version,uint32_t min,struct os_module_ref_v1 *out){
    assert(!held && id==OS_MOD_VFS && version==OS_MODULE_ABI_V1 && min==vfs.abi.size);
    if (qa_module_event(1)) return -1;
    held=1;
    *out=(struct os_module_ref_v1){.iface=&vfs.abi,.token=1};
    return OS_MODULE_OK;
}
int os_module_release_v1(uint64_t token){
    assert(held && token==1);
    held=0;
    return qa_module_event(2)?-1:OS_MODULE_OK;
}
void os_vfs_reset_v1(void){assert(!held);qa_module_event(3);}
