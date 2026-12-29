/* Host boundary test. Only register reads, EFI services, and the mapper
 * are simulated. No real PCI, page tables, EBS, disk or firmware accesses. */
#include <assert.h>
#include <stdio.h>
#include <string.h>
#include <os/arch.h>
#include "src/boot/uefi.c"

static const struct {
    uint8_t dev, fn;
    uint32_t id, cls, hdr;
} profile[] = {
    {0x00,0,0x71908086,0x06000001,0},
    {0x01,0,0x71918086,0x06040001,0x010000},
    {0x07,0,0x71108086,0x06010008,0x800000},
    {0x07,1,0x71118086,0x01018a01,0},
    {0x07,3,0x71138086,0x06800008,0},
    {0x0f,0,0x040515ad,0x03000001,0},
    {0x10,0,0x07e015ad,0x01060100,0},
};
enum { COUNT=7, SATA=6 };
_Static_assert(VMWARE_MINIMAL_FUNCTIONS==7 && VMWARE_SATA_PAGE==0xff818000u,"profile");
struct input {
    struct efi_pci_io pci;
    size_t seg,bus,dev,fn;
    uint32_t reg[16];
    bool bad_location, bad_read;
};
static struct input cards[COUNT];
static uint32_t address;
static bool host_ok, bar_ok;
static uint32_t in32(uint16_t port) {
    if (port==0xcf8) return address;
    assert(port==0xcfc);
    unsigned b=address>>16 &255, d=address>>11 &31, f=address>>8 &7, i=(address>>2)&63;
    assert(i<16);
    for (unsigned n=0;n<COUNT;++n)
        if(cards[n].bus==b && cards[n].dev==d && cards[n].fn==f)
            return cards[n].reg[i];
    return UINT32_MAX;
}
static void out32(uint16_t port,uint32_t value) { assert(port==0xcf8); address=value; }
#define os_in32 in32
#define os_out32 out32
#define os_out16(p,v) ((void)(p),(void)(v),assert(0))
#include "src/arch/x86_64/pci.c"
#undef os_in32
#undef os_out32
#undef os_out16
/* Test selector replaces only the host CPUID predicate and host bridge
 * shortcut; the seven live predicates and real snapshot are still used. */
#define vmware_host() (host_ok)
#include "src/arch/x86_64/pci_io.c"
#undef vmware_host
bool os_x86_pci_bar_allowed_v1(uint32_t first,uint32_t limit) {
    return bar_ok && first<limit;
}
static unsigned special_calls,generic_calls;
bool os_x86_map_vmware_sata_v1(void) {
    ++special_calls;
    return os_x86_vmware_sata_ready_v1();
}
bool os_x86_map_mmio_page_v1(uint32_t page) {
    ++generic_calls;
    return page<=PC_IOAPIC_BASE;
}

static efi_status locate_card(struct efi_pci_io *p,size_t *s,size_t *b,size_t *d,size_t *f){
    struct input *a=(void *)p;
    if(a->bad_location) return EFI_NOT_FOUND;
    *s=a->seg; *b=a->bus; *d=a->dev; *f=a->fn; return 0;
}
static efi_status cfg_read(struct efi_pci_io *p,unsigned width,uint32_t offset,size_t n,void *out) {
    struct input *a=(void *)p;
    assert(width==2 && !offset && n==16);
    if(a->bad_read) return EFI_NOT_FOUND;
    memcpy(out,a->reg,sizeof a->reg); return 0;
}
static unsigned n_handles=COUNT;
static efi_status handles(uint32_t type,const struct efi_guid *id,void *key,size_t *size,void **list) {
    assert(type==2 && id && id->a==0x4cf5b200 && !key && *size==COUNT*sizeof(void *));
    *size=n_handles*sizeof(void *);
    if (n_handles>COUNT) return EFI_BUFFER_TOO_SMALL;
    for (unsigned i=0;i<n_handles;++i) list[i]=&cards[COUNT-1-i]; /* order independent */
    return 0;
}
static efi_status handle(void *h,const struct efi_guid *id,void **out) {
    assert(h && id->a==0x4cf5b200); *out=h; return 0;
}
static struct efi_boot_services bs={.locate_handle=handles,.handle_protocol=handle};
static void reset_input(void) {
    for(unsigned i=0;i<COUNT;i++) {
        cards[i]=(struct input){.pci={.read=cfg_read,.location=locate_card},
            .dev=profile[i].dev, .fn=profile[i].fn,
            .reg={[0]=profile[i].id,[2]=profile[i].cls,[3]=profile[i].hdr}};
    }
    cards[1].reg[6]=0x00010100; /* AGP bridge to empty bus 1 */
    cards[SATA].reg[1]=0x00100006;
    cards[SATA].reg[9]=0xff818000;
    cards[SATA].reg[11]=0x07e015ad;
    n_handles=COUNT;
    host_ok=bar_ok=true;
}
static void snapshot(void) {
    initialized=false; topology=false;
    memset(buses,0,sizeof buses);
    const struct os_pci_inventory_v1 *inv=os_pci_inventory_init_v1();
    assert(inv->count==COUNT && inv->cached);
}
static unsigned fw,kern,map,stale,legacy;
#define CHECK(k,v) do{ assert(v); ++(k); }while(0)
static void efi_checks(void) {
    reset_input();
    CHECK(fw,vmware_sata_config(&bs));
    n_handles=6; CHECK(fw,!vmware_sata_config(&bs));
    n_handles=8; CHECK(fw,!vmware_sata_config(&bs));
    for(unsigned i=0;i<COUNT;i++){
        reset_input();cards[i].reg[0]^=1; CHECK(fw,!vmware_sata_config(&bs));
        reset_input();cards[i].reg[2]^=0x100; CHECK(fw,!vmware_sata_config(&bs));
        reset_input();cards[i].reg[3]^=0x10000; CHECK(fw,!vmware_sata_config(&bs));
        reset_input();cards[i].bad_read=true; CHECK(fw,!vmware_sata_config(&bs));
        reset_input();cards[i].bad_location=true; CHECK(fw,!vmware_sata_config(&bs));
        reset_input();cards[i].seg=1; CHECK(fw,!vmware_sata_config(&bs));
        reset_input();cards[i].bus=1; CHECK(fw,!vmware_sata_config(&bs));
        reset_input();cards[i]=cards[(i+1)%COUNT]; CHECK(fw,!vmware_sata_config(&bs));
        reset_input();cards[i].fn=8; CHECK(fw,!vmware_sata_config(&bs));
    }
    for(unsigned k=0;k<6;k++) {
        static const unsigned idx[]={1,2,3,8,9,11};
        static const uint32_t delta[]={2,1,0x800000,4,4096,1};
        reset_input();cards[SATA].reg[idx[k]]^=delta[k];CHECK(fw,!vmware_sata_config(&bs));
    }
}
static void map_checks(void) {
    const uint64_t a=0xff818000, b=0xff819000;
    struct os_boot_info boot={.image_base=a-4096,.image_size=4096,
        .framebuffer={.base=b,.size=4096}};
    struct efi_memory_descriptor d={.type=7,.physical_start=a-4096,.pages=1};
    map_size_bytes=descriptor_stride=sizeof d;
#define PUT() memcpy(map_buffer,&d,sizeof d)
    PUT(); CHECK(map,sata_page_clear(&boot));
    d.physical_start=b; PUT(); CHECK(map,sata_page_clear(&boot));
    for(unsigned type=0;type<16;type++) {
        d.type=type; d.physical_start=a;
        d.attributes=(type==5 || type==6)?EFI_MEMORY_RUNTIME:0;
        PUT(); CHECK(map,!sata_page_clear(&boot));
    }
    d.physical_start=a-4096;d.pages=2;PUT(); CHECK(map,!sata_page_clear(&boot));
    d.pages=1; d.physical_start=UINT64_MAX-4095; PUT(); CHECK(map,!sata_page_clear(&boot));
    d.physical_start=b;PUT();
    boot.image_size++;CHECK(map,!sata_page_clear(&boot)); boot.image_size--;
    boot.framebuffer.base--;CHECK(map,!sata_page_clear(&boot));
    boot.framebuffer.base=UINT64_MAX-1;CHECK(map,!sata_page_clear(&boot));
    boot.framebuffer.base=b;
    map_size_bytes--; CHECK(map,!sata_page_clear(&boot));map_size_bytes++;
    descriptor_stride=0; CHECK(map,!sata_page_clear(&boot));descriptor_stride=sizeof d;
    CHECK(map,!sata_page_clear(NULL));
#undef PUT
}
static void kernel_checks(void) {
    reset_input();
    snapshot();assert(topology);
    struct os_pci_function f=functions[SATA];
    vmware_sata=vmware_sata_config(&bs);
    CHECK(kern,os_x86_vmware_sata_ready_v1());
    for(uint32_t bytes=0;bytes<=0x1100;bytes+=0x80) {
        struct os_pci_window_v1 w=os_arch_pci_window_v1(&f,5,0xff818000,bytes);
        if(bytes==0 || (bytes>=0x180 && bytes<=4096)) {
            CHECK(kern,w.space==OS_PCI_MMIO_V1 && w.bar==5 && w.first==0xff818000 && w.limit==0xff819000);
        } else {CHECK(kern,w.space==0);}
    }
    CHECK(kern,os_arch_pci_map_v1(0xff818000,0xff819000));
    CHECK(kern,!os_arch_pci_map_v1(0xff818000,0xff81a000));
    CHECK(kern,special_calls==1 && !generic_calls);
    for(unsigned i=0;i<COUNT;i++) {
        reset_input();cards[i].reg[0]^=1;CHECK(kern,!os_x86_vmware_sata_ready_v1());
        reset_input();cards[i].reg[2]^=0x100;CHECK(kern,!os_x86_vmware_sata_ready_v1());
        reset_input();cards[i].reg[3]^=0x10000;CHECK(kern,!os_x86_vmware_sata_ready_v1());
    }
    for(unsigned k=0;k<6;k++) {
        static const unsigned idx[]={1,2,3,8,9,11};
        static const uint32_t delta[]={2,1,0x800000,4,4096,1};
        reset_input();cards[SATA].reg[idx[k]]^=delta[k];CHECK(kern,!os_x86_vmware_sata_ready_v1());
    }
    reset_input(); host_ok=false;CHECK(kern,!os_x86_vmware_sata_ready_v1());
    reset_input(); bar_ok=false;CHECK(kern,!os_x86_vmware_sata_ready_v1());
    reset_input(); vmware_sata=false;
    CHECK(legacy,!os_arch_pci_window_v1(&f,5,0xff818000,0).space);
    cards[SATA].reg[9]=0xfebf0000;
    CHECK(legacy,os_arch_pci_window_v1(&f,5,0xfebf0000,0).space==OS_PCI_MMIO_V1);
    CHECK(legacy,os_arch_pci_window_v1(&f,5,0xfebf0000,0x1100).limit==0xfebf2000);
    reset_input(); vmware_sata=true;
    for(unsigned n=0;n<3;n++) {
        struct os_pci_function wrong=f;
        if(n==0)wrong.bus=cards[SATA].bus=1;
        if(n==1)wrong.device=cards[SATA].dev=17;
        if(n==2)wrong.function=cards[SATA].fn=1;
        CHECK(kern,!os_arch_pci_window_v1(&wrong,5,0xff818000,0).space);
        reset_input();
    }
    inventory.cached=false; CHECK(kern,!os_x86_vmware_sata_ready_v1()); inventory.cached=true;
    inventory.count--; CHECK(kern,!os_x86_vmware_sata_ready_v1()); inventory.count++;
    reset_input(); cards[1].reg[6]=0;snapshot(); CHECK(kern,topology && os_x86_vmware_sata_ready_v1());
    /* Seven input functions but a different immutable device ID from
     * the one attested by EFI and now read from live configuration. */
    for(unsigned i=0;i<COUNT;i++) {
        reset_input();
        cards[i].reg[0]^=0x10000;
        snapshot(); assert(topology);
        reset_input();
#ifdef EXPECT_PREVIOUS
        CHECK(stale,os_x86_vmware_sata_ready_v1());
#else
        CHECK(stale,!os_x86_vmware_sata_ready_v1());
#endif
    }
    reset_input();cards[5].dev=14;snapshot();assert(topology);reset_input();
#ifdef EXPECT_PREVIOUS
    CHECK(stale,os_x86_vmware_sata_ready_v1());
#else
    CHECK(stale,!os_x86_vmware_sata_ready_v1());
#endif
    reset_input();snapshot(); CHECK(kern,os_x86_vmware_sata_ready_v1());
}
int main(void) {
    efi_checks();map_checks();kernel_checks();
    printf("PASS firmware=%u map=%u kernel=%u legacy=%u snapshot_%s=%u\n",
           fw,map,kern,legacy,
#ifdef EXPECT_PREVIOUS
           "old_accepts",
#else
           "rejects",
#endif
           stale);
    return 0;
}
