/* Synthetic host handoff: enter the production EFI path and then the
 * real PCI scan + PCI I/O lease API. No hardware, page tables or DMA.
 * The host CPUID and low-level hardware interfaces are synthetic. */
#include <setjmp.h>
#include <stdlib.h>
#include "src/arch/x86_64/vmware.h"
static bool host_ok;
#define vmware_guest() (host_ok)
#define main profile_entry
#include "profile.c"
#undef main
#undef vmware_guest

static struct efi_loaded_image image = {.base=(void *)0x100000, .size=0x2000};
static struct efi_mode_info mi = {.width=640,.height=480,.pixels_per_scanline=640};
static struct efi_mode m = {.info=&mi,.info_size=sizeof mi,
    .framebuffer_base=0xc0000000,.framebuffer_size=640*480*4};
static struct efi_gop gop = {.mode=&m};
static jmp_buf handoff;
static bool guard;
static unsigned exits, reads, maps, attempts, checks;
static bool early_overlap, final_overlap;
static efi_status protocol(void *h,const struct efi_guid *id,void **out) {
    assert(!maps && !exits);
    if(h==&image) {
        assert(!memcmp(id,&loaded_image_id,sizeof *id));
        *out=&image; return 0;
    }
    ++reads;
    return handle(h,id,out);
}
static efi_status graphics(const struct efi_guid *id,void *registration,void **out){
    assert(!maps && !exits && !registration && !memcmp(id,&graphics_output_id,sizeof *id));
    *out=&gop; return 0;
}
static efi_status memory(size_t *size, void *data, size_t *key,size_t *stride,uint32_t *version) {
    assert(maps==exits && maps<attempts);
    ++maps;
    bool conflict=maps<attempts?early_overlap:final_overlap;
    const struct efi_memory_descriptor desc[]={
        {.type=1,.physical_start=0x100000,.pages=2},
        {.type=7,.physical_start=0x200000,.pages=0x4000},
        {.type=0,.physical_start=conflict?VMWARE_SATA_PAGE:VMWARE_SATA_PAGE+4096,.pages=1}
    };
    assert(*size>=sizeof desc);
    memcpy(data,desc,sizeof desc);
    *stride=sizeof desc[0]; *size=sizeof desc; *version=1; *key=maps;
    return 0;
}
static efi_status leave(void *h,size_t key) {
    assert(h==&image && key==maps && exits+1==maps);
    ++exits; return exits==attempts?0:EFI_INVALID_PARAMETER;
}
const struct os_serial os_boot_serial={0};
void os_serial_init(const struct os_serial *s) {assert(s);}
void os_log(const char *s){assert(s);}
void os_log_hex(uint64_t x){(void)x;abort();}
_Noreturn void os_panic(const char *s) {fprintf(stderr,"panic: %s\n",s);abort();}
_Noreturn void os_boot_enter(const struct os_boot_info *b) {
    assert(b && b->firmware==OS_FIRMWARE_UEFI && os_boot_map_valid_v1(b));
    assert(b->framebuffer.width==640 && b->image_base==0x100000);
    longjmp(handoff,1);
}
/* No ACPI roots are offered to this loader fixture. */
bool os_x86_capture_madt_v1(os_acpi_view_v1 view,const void *ctx,uint64_t addr){
    (void)view;(void)ctx;(void)addr;abort();
}
void os_x86_capture_mcfg_v1(os_acpi_view_v1 view,const void *ctx,uint64_t addr,os_x86_mmio_range_v1 ok){
    (void)view;(void)ctx;(void)addr;(void)ok;abort();
}
void os_x86_capture_iommu_v1(os_acpi_view_v1 view,const void *ctx,uint64_t addr,os_x86_mmio_range_v1 ok){
    (void)view;(void)ctx;(void)addr;(void)ok;abort();
}
bool os_preempt_disable_v1(void) {assert(!guard);guard=true;return true;}
bool os_preempt_enable_v1(void) {assert(guard);guard=false;return true;}

enum trials {COLD, BLOCKED_FINAL, CLEARED_FINAL, NO_GUEST, SHORT_EFI, BAD_SNAPSHOT, BAD_HEADER, FINAL};
static void exercise(enum trials t) {
    reset_input();exits=reads=maps=0;
    early_overlap=t==CLEARED_FINAL;final_overlap=t==BLOCKED_FINAL;
    attempts=t==COLD?1:t==FINAL?4:2;
    host_ok=t!=NO_GUEST;
    if(t==SHORT_EFI)n_handles=6;
    if(t==BAD_HEADER)cards[SATA].reg[11]=0;
    bs.header.signature=UINT64_C(0x56524553544f4f42);
    bs.header.size=sizeof bs;
    bs.get_memory_map=memory;bs.exit_boot_services=leave;
    bs.handle_protocol=protocol;bs.locate_protocol=graphics;
    struct efi_system_table system_table={
        .header={.signature=UINT64_C(0x5453595320494249),.size=sizeof system_table},.boot_services=&bs};
    if(!setjmp(handoff)) {
        (void)efi_main(&image,&system_table);
        abort();
    }
    CHECK(checks,exits==attempts && maps==attempts);
    CHECK(checks,reads==((t==NO_GUEST||t==SHORT_EFI)?0u:t==BAD_HEADER?1u:7u));
    bool expected=t==COLD || t==CLEARED_FINAL || t==BAD_SNAPSHOT || t==FINAL;
    CHECK(checks,os_uefi_vmware_sata_v1()==expected);
    reset_input();
    if(t==BAD_SNAPSHOT)cards[5].reg[2]^=0x100;
    snapshot();assert(topology);
    reset_input();
    struct os_pci_function pci=functions[SATA];
    struct os_pci_io_lease_v1 lease=os_pci_io_reserve_v1(&pci,&cards[SATA],5,VMWARE_SATA_PAGE);
    bool allowed=expected && t!=BAD_SNAPSHOT;
    CHECK(checks,(lease.token!=0)==allowed);
    CHECK(checks,!os_pci_io_query_v1(&pci).space && !generic_calls && !special_calls);
    if(!allowed)return;
    CHECK(checks,!os_pci_io_reserve_v1(&pci,&cards[0],5,VMWARE_SATA_PAGE).token);
    if(t!=FINAL){
        /* Ensure bind checks the live profile again and leaves no lease. */
        cards[3].reg[0]^=1;
        CHECK(checks,!os_pci_io_bind_v1(lease) && !special_calls);
        CHECK(checks,os_pci_io_release_v1(lease) && !os_pci_io_release_v1(lease));
        return;
    }
    CHECK(checks,os_pci_io_bind_v1(lease) && special_calls==1);
    CHECK(checks,!os_pci_io_release_v1(lease) && !os_pci_io_bind_v1(lease));
    CHECK(checks,!os_pci_io_extend_v1(lease,0x1080));
    cards[2].reg[0]^=1;
    CHECK(checks,!os_pci_io_extend_v1(lease,0x1000));
    reset_input();
    CHECK(checks,os_pci_io_extend_v1(lease,0x1000));
    CHECK(checks,!os_pci_io_extend_v1(lease,0x1000));
    struct os_pci_window_v1 w=os_pci_io_query_v1(&pci);
    CHECK(checks,w.space==OS_PCI_MMIO_V1 && w.bar==5 && w.first==VMWARE_SATA_PAGE &&
        w.limit==VMWARE_SATA_PAGE+4096 && special_calls==1 && !generic_calls);
}
int main(void){
    for(enum trials t=COLD;t<=FINAL;t++)exercise(t);
    assert(!guard);
    printf("PASS EFI-handoff+PCI-lease trials=8 checks=%u special_page=%u generic_pages=%u\n",
            checks,special_calls,generic_calls);
}
