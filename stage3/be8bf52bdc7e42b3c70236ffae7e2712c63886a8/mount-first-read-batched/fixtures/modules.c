#include <assert.h>
#include "src/kernel/module_services.c"
static struct os_module_ref_v1 held;
static struct storage_module_v1 backend;
static const struct os_ext4_module_v1 hfs={.abi=ABI(os_ext4_module_v1),.inspect=inspect_ext4};
static const struct os_module_desc_v1 catalog_test[] = {
  DESC(OS_MOD_STORAGE,0,0,0,backend,0,0,0),
  DESC(OS_MOD_EXT4_PROBE,0,probe_deps,COUNT(probe_deps),hfs,probe_init,probe_fini,0)
};
static enum os_partuuid_status_v1 reject_visit(const char *key,uint32_t len,os_installed_run_visit_v1 call,void *result){
    (void)key;(void)len;(void)call;(void)result;assert(!"older table tail accessed");return OS_PARTUUID_INVALID;
}
void start_provider(unsigned mode) {
    backend=(struct storage_module_v1){.abi=ABI(storage_module_v1),
        .inspect=os_disk_visit_partition_v1,.inventory=os_disk_installed_inventory_v1,
        .geometry=os_disk_geometry_v1,.inspect_runs=(mode==1)?os_disk_visit_runs_v1:(mode==2?NULL:reject_visit)};
    if(!mode)backend.abi.size=offsetof(struct storage_module_v1,inspect_runs);
    assert(os_modules_boot_v1(catalog_test,COUNT(catalog_test),0,0)==OS_MODULE_OK);
    assert(os_module_acquire_v1(OS_MOD_EXT4_PROBE,OS_MODULE_ABI_V1,sizeof hfs,&held)==OS_MODULE_OK);
    assert(os_module_stop_v1(OS_MOD_STORAGE)==OS_MODULE_BUSY);
    assert(os_module_stop_v1(OS_MOD_EXT4_PROBE)==OS_MODULE_BUSY);
}
void stop_provider(void) {
    assert(os_module_release_v1(held.token)==OS_MODULE_OK);
    assert(os_module_stop_v1(OS_MOD_EXT4_PROBE)==OS_MODULE_OK);
    assert(!probe_storage);assert(os_module_stop_v1(OS_MOD_STORAGE)==OS_MODULE_OK);
}
uint32_t host_root(const char*k,uint32_t n,enum os_ext4_status_v1*s,struct os_ext4_report_v1*r){
    return inspect_ext4(k,n,s,r);
}
uint32_t host_home(const char*k,uint32_t n,const uint8_t*u,enum os_ext4_status_v1*s,struct os_ext4_report_v1*r){
    return inspect_installed_home(k,n,u,s,r);
}
bool host_ro(const struct os_installed_location_v1*l){return mounted_read_only(l);}
int32_t host_visit(const char*k,uint32_t n,const struct os_installed_request_v1*r){return visit_path(k,n,r);}
