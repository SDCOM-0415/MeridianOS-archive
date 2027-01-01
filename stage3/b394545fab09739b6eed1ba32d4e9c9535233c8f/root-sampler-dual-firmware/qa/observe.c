// Test-only entry. No deployment slot, issuer, service scheduler or Shell.
#include "src/kernel/module_services.c"
#include <os/boot.h>
#include <os/iommu.h>
#include <os/memory.h>
#include <os/pci.h>
#include "src/kernel/slab.h"
#include "src/vendor/bearssl/inner.h"

#if OS_INSTALLED_AUTHORITY || OS_NATIVE_GATE || OS_PROCESS_TASKS || OS_SERVICE_TASKS || defined(OS_LIVE_MEDIA)
#error QA only: no deployment or interactive mode
#endif
extern const uint8_t qa_record[256];
extern uint32_t qa_observe(const uint8_t[256],bool (*)(struct os_installed_inventory_v1 *),
    os_installed_inspect_root_v1,os_installed_inspect_home_v1,
    bool (*)(const struct os_installed_location_v1 *),os_installed_visit_v1,uint64_t[6]);
_Noreturn void os_arch_halt(void);

static uint32_t qa_run(const struct os_boot_info *info,uint64_t times[6]) {
    if (!os_memory_init(info) || !os_paging_init(info) || !os_memory_test()) return 1;
    os_slab_end_boot_v1();
    os_interrupts_init();
    if (!os_pci_inventory_init_v1()->cached) return 2;
    os_pci_init_extended_v1(info);
    os_scheduler_init();
    os_iommu_init_v1(info);
    if (!os_disk_init_v1() || !os_scheduler_service_context_v1()) return 3;
    static const struct storage_module_v1 devices = {
        ABI(storage_module_v1), .inspect = os_disk_visit_partition_v1,
        .inventory = os_disk_installed_inventory_v1, .geometry = os_disk_geometry_v1,
        .inspect_runs = os_disk_visit_runs_v1,
    };
    static const struct installed_ext4_v1 volumes = {
        .base = {.abi = ABI(installed_ext4_v1), .inspect = inspect_ext4},
        .check = check_system, .visit = visit_path, .inspect_home = inspect_installed_home,
    };
    static const struct os_module_desc_v1 catalog[] = {
        DESC(OS_MOD_STORAGE, OS_MODULE_REQUIRED, 0, 0, devices, 0, 0, 0),
        DESC(OS_MOD_EXT4_PROBE, OS_MODULE_REQUIRED, probe_deps, COUNT(probe_deps),
             volumes.base, probe_init, probe_fini, 0),
        DESC(OS_MOD_VFS, OS_MODULE_REQUIRED, installed_deps, COUNT(installed_deps),
             installed_vfs, installed_start, installed_stop, 0),
    };
    if (os_modules_boot_v1(catalog, COUNT(catalog), 0, 0) != OS_MODULE_OK) return 4;
    struct os_module_ref_v1 vfs;
    if (os_module_acquire_v1(OS_MOD_VFS,OS_MODULE_ABI_V1,installed_vfs.abi.size,&vfs)!=OS_MODULE_OK) return 5;
    uint32_t rc=6;
    if (vfs.iface==&installed_vfs.abi && probe_storage==&devices && mounted_ext4==&volumes) {
        rc=qa_observe(qa_record,probe_storage->inventory,mounted_ext4->base.inspect,
                      mounted_ext4->inspect_home,mounted_read_only,mounted_ext4->visit,times);
    }
    if (os_module_release_v1(vfs.token)!=OS_MODULE_OK) return 7;
    return rc;
}

_Noreturn void os_kernel_main(const struct os_boot_info *info) {
    const char *error = os_boot_validate_v1(info);
    if (error) os_panic(error);
    os_serial_init(&info->serial);
    os_interrupts_prepare();
    os_log_screen_init(&info->framebuffer);
    os_log("Meridian OS | x86-64 | ROOTQA isolated read-only sample\n");
    os_log(info->firmware==OS_FIRMWARE_BIOS ? "BIOS: long mode handoff complete\n" :
                                               "UEFI: ExitBootServices complete\n");
    uint64_t times[6]={0};
    const uint32_t status=qa_run(info,times);
    if (status) { os_log("ROOTQA: FAIL stage="); os_log_uint(status); }
    else {
        os_log(qa_record[15]==1?"ROOTQA: PASS layout=A ticks=":"ROOTQA: PASS layout=B ticks=");
        os_log_uint(times[1]-times[0]); os_log("+"); os_log_uint(times[2]-times[1]);
        os_log(" total="); os_log_uint(times[2]-times[0]);
        os_log(" reads="); os_log_uint(times[4]-times[3]);
        os_log("+"); os_log_uint(times[5]-times[4]);
    }
    os_log("\nROOTQA: HALT no publication no services\n");
    os_arch_halt();
}

bool os_installed_sha256_v1(const uint8_t *data, uint32_t length, uint8_t out[32]) {
    if (!data || !length || length > 65536 || !out) return false;
    br_sha256_context ctx;
    br_sha256_init(&ctx);
    br_sha256_update(&ctx, data, length);
    br_sha256_out(&ctx, out);
    return true;
}
