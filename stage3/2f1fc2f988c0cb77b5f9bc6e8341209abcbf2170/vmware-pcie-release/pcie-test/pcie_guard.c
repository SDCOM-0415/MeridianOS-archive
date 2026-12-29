/* Host-only. Build with run.sh. Fake ACPI, config, MMIO and inventory; no hardware access. */
#include <assert.h>
#include <stdint.h>
#include <stdbool.h>
#include <stdio.h>
#include <string.h>
#include <os/pci.h>

bool guest;
#define OS_X86_PCIE_REGISTERS_H
static uint32_t ecam_dword(uint32_t page, uint16_t offset);
#include "pcie.c"

static uint8_t rsdp[36], sdt[44], mcfg[60];
static struct os_boot_info boot;
static struct os_pci_function slots[32];
static struct os_pci_inventory_v1 inv;
static bool fault_id, fault_ecam, deny, fault_host, fail_map, desync, drop_after;
static uint32_t exbar, header, port_cap, ext_head;
static uint8_t ptr;
static unsigned maps, ext_reads, range_checks, runs;
static uint64_t range_start, range_end;

static void put(uint8_t *p, uint64_t value, unsigned len) {
    for (unsigned i=0; i<len; i++) p[i] = (uint8_t)(value >> (8*i));
}

static void seal(uint8_t *p, unsigned len, unsigned off) {
    p[off] = 0;
    for (unsigned i=0; i<len; i++) if (i != off) p[off] -= p[i];
}

static const uint8_t *view(const void *map, uint64_t pos, size_t n) {
    (void)map;
    if (pos == 0x1000 && n <= sizeof rsdp) return rsdp;
    if (pos == 0x2000 && n <= sizeof sdt) return sdt;
    if (pos == 0x3000 && n <= sizeof mcfg) return mcfg;
    return NULL;
}

static bool check_range(const void *map, uint64_t start, uint64_t end) {
    (void)map;
    range_checks++;
    range_start = start;
    range_end = end;
    return !deny;
}

static void setup(bool vm, enum os_firmware fw, uint64_t base, uint8_t last,
                  unsigned n, unsigned version, unsigned kind) {
    runs++;
    guest = vm;
    initialized = window_admitted = direct_msi = vmware_profile = false;
    fault_id = fault_ecam = deny = fault_host = fail_map = desync = drop_after = false;
    aperture = count = maps = ext_reads = range_checks = 0;
    range_start = range_end = 0;
    memset(admitted, 0, sizeof admitted);
    memset(rsdp, 0, sizeof rsdp);
    memset(sdt, 0, sizeof sdt);
    memset(mcfg, 0, sizeof mcfg);
    const bool efi = fw == OS_FIRMWARE_UEFI;
    memcpy(rsdp,"RSD PTR ",8);
    rsdp[15] = efi ? 2 : 0;
    put(rsdp + 16, 0x2000, 4);
    seal(rsdp, 20, 8);
    if (efi) {
        put(rsdp + 20, 36, 4);
        put(rsdp + 24, 0x2000, 8);
        seal(rsdp, 36, 32);
    }
    memcpy(sdt,efi ? "XSDT" : "RSDT",4);
    put(sdt + 4,efi ? 44 : 40,4);
    put(sdt + 36,0x3000,efi ? 8 : 4);
    seal(sdt,efi ? 44 : 40,9);
    memcpy(mcfg,"MCFG",4);
    put(mcfg+4,60,4);
    mcfg[8] = 1;
    put(mcfg+44,base,8);
    mcfg[55] = last;
    seal(mcfg,60,9);
    exbar = (uint32_t)base | 1;
    boot = (struct os_boot_info){.firmware=fw, .image_base=0x400000, .image_size=4096,
                                .framebuffer={.base=0x600000,.size=4096}};
    header = 0x810000;
    ptr = 0x50;
    ext_head = 0x10001;
    port_cap = 0x10 | (version << 16) | (kind << 20);
    assert(n<=32);
    inv = (struct os_pci_inventory_v1){.cached=true,.count=n};
    for (unsigned i=0; i<n; i++) slots[i]=(struct os_pci_function){
        .bus=0, .device=0x15+i/8, .function=i%8, .class_code=6, .subclass=4,
        .vendor_id=0x15ad,.device_id=0x07a0};
}

uint32_t os_pci_read32(const struct os_pci_function *f, uint8_t reg) {
    if (!f->bus && !f->device && !f->function) {
        switch (reg) {
        case 0: return fault_host ? UINT32_MAX : guest ? 0x71908086 : 0x29c08086;
        case 8: return 0x06000000;
        case 0x60: return exbar;
        default: return 0;
        }
    }
    switch (reg) {
    case 0: return fault_id ? 0 : ((uint32_t)f->device_id<<16)|f->vendor_id;
    case 4: return 1u<<20;
    case 8: return ((uint32_t)f->class_code<<24)|((uint32_t)f->subclass<<16)|
                   ((uint32_t)f->prog_if<<8);
    case 0x0c: return header;
    case 0x34: return ptr;
    default: return reg == ptr ? port_cap : 0;
    }
}

static uint32_t ecam_dword(uint32_t page, uint16_t offset) {
    assert(!(offset & 3) && offset<=0xffc);
    for (size_t i=0; i<inv.count; ++i) {
        const struct os_pci_function *f=&slots[i];
        uint64_t addr=range_start+((uint64_t)f->bus<<20)+((uint64_t)f->device<<15)+
                      ((uint64_t)f->function<<12);
        if (page!=addr) continue;
        if (offset<0x100) {
            if (fault_ecam && offset==0) return UINT32_MAX;
            if (desync && offset==ptr) return port_cap ^ (1u<<20);
            return os_pci_read32(f,(uint8_t)offset);
        }
        ext_reads++;
        if (drop_after) port_cap &= ~(15u<<20);
        return offset==0x100 ? ext_head : 0x12345678;
    }
    assert(!"unknown mapped function");
    return 0;
}

bool os_x86_map_mmio_page_v1(uint32_t page) {
    assert(!(page & 4095) && range_checks==1 && page>=range_start &&
           (uint64_t)page+4096 <= range_end);
    maps++;
    return !fail_map;
}
const char *os_boot_validate_v1(const struct os_boot_info *b) {
    return b->firmware!=OS_FIRMWARE_UEFI && b->firmware!=OS_FIRMWARE_BIOS ? "fw" : NULL;
}
const struct os_pci_inventory_v1 *os_pci_inventory_init_v1(void) { return &inv; }
size_t os_pci_walk(os_pci_visit visit, void *ctx) {
    for (size_t i=0; i<inv.count; i++) visit(&slots[i],ctx);
    return inv.count;
}
const struct os_iommu_info_v1 *os_iommu_query_v1(void) {
    static const struct os_iommu_info_v1 info={.direct=true};
    return &info;
}
void os_log(const char *s) { (void)s; }
void os_log_hex(uint64_t x) { (void)x; }
void os_log_uint(uint64_t x) { (void)x; }

static void init(void) {
    os_x86_capture_mcfg_v1(view,NULL,0x1000,check_range);
    os_pci_init_extended_v1(&boot);
}

static void demo(void) {
    setup(true, OS_FIRMWARE_BIOS, 0xf0000000, 127, 32, 2, 4);
    init();
    size_t roots = count;
    setup(true, OS_FIRMWARE_UEFI, 0xe0000000, 127, 1, 4, 0);
    init();
    size_t wrong = count;
    setup(false, OS_FIRMWARE_UEFI, 0xf0000000, 255, 1, 2, 0);
    init();
    printf("root(v2,type4)=%zu/32 nonroot(v4,type0)=%zu Q35_0xf0000000_admitted=%d\n",
           roots,wrong,window_admitted);
#ifdef EXPECT_OLD
    assert(roots==0 && wrong==1 && window_admitted);
#else
    assert(roots==32 && wrong==0 && !window_admitted);
#endif
}

#ifndef EXPECT_OLD
static void window_matrix(enum os_firmware fw, uint32_t vm_base) {
    const uint64_t bases[]={0,0x70000000,0x80000000,0x90000000,0xa0000000,
        0xb0000000,0xc0000000,0xd0000000,0xe0000000,0xe0001000,0xe8000000,
        0xf0000000,0xf8000000,0x100000000ull,0x1e0000000ull,UINT64_MAX};
    const uint8_t buses[]={0,126,127,128,254,255};
    for (unsigned vm=0; vm<2; vm++) {
        for (size_t i=0; i<sizeof bases/sizeof *bases; i++) {
            uint64_t b=bases[i];
            for (size_t j=0; j<sizeof buses; j++) {
                uint8_t last=buses[j];
                bool valid_q=last==255 && b>=0x80000000 && b<=0xe0000000 &&
                             !(b&0x0fffffff);
                bool valid_vm=vm && last==127 && (b==0xe0000000 || b==0xf0000000);
                bool valid=(valid_q && !vm) || (valid_vm && b==vm_base);
                setup(vm,fw,b,last,1,2,4);
                init();
                assert((range_checks==1)==(valid_q||valid_vm));
                assert(vmware_profile==valid_vm);
                assert(aperture==((valid_vm || valid_q) ? b : 0));
                if (range_checks) assert(range_start==b &&
                    range_end==b+(valid_vm ? 0x08000000 : 0x10000000));
                assert(window_admitted==valid && maps==valid && count==valid);
                if (valid) {
                    assert(!os_x86_pci_bar_allowed_v1((uint32_t)b,(uint32_t)b+4096));
                    assert(!os_x86_pci_bar_allowed_v1((uint32_t)range_end-4096,
                                                     (uint32_t)range_end));
                    assert(os_x86_pci_bar_allowed_v1((uint32_t)range_end,
                                                    (uint32_t)range_end+4096));
                    assert(os_x86_q35_window_v1(0x60000000,4096)==!vm);
                    assert(!os_x86_q35_msi_allowed_v1(0x60000000,4096));
                }
            }
        }
    }
    setup(false,fw,0xe0000000,255,1,1,0);
    slots[0].bus=255; slots[0].device=31; slots[0].function=7;
    init();
    assert(count==1 && admitted[0].page==0xeffff000u);
    uint32_t value;
    assert(os_pcie_read32_v1(slots,0xffc,&value)==OS_PCI_CAPS_OK && value==0x12345678);
    exbar ^= 1;
    assert(os_pcie_read32_v1(slots,0xffc,&value)==OS_PCI_CAPS_UNAVAILABLE && value==0);
}

static void port_matrix(enum os_firmware fw, uint32_t base) {
    for (unsigned v=0; v<16; v++) for (unsigned t=0; t<16; t++) {
        bool root=v!=0 && t==4;
        setup(true,fw,base,127,1,v,t);
        init();
        assert(window_admitted==root && count==root && maps==root);
        uint32_t value=UINT32_MAX;
        assert(os_pcie_read32_v1(slots,0x100,&value)==
               (root ? OS_PCI_CAPS_OK : OS_PCI_CAPS_UNSUPPORTED));
        assert(value==(root ? ext_head : 0) && ext_reads==root);
    }
    setup(true,fw,base,127,32,1,4);
    init();
    assert(count==32 && maps==32 && window_admitted);
    for (unsigned i=0; i<32; i++) {
        struct os_pcie_caps_v1 caps;
        assert(os_pcie_capabilities_v1(&slots[i],&caps)==OS_PCI_CAPS_OK);
        assert(caps.count==1 && caps.entries[0].offset==0x100 && caps.entries[0].id==1);
    }
    assert(ext_reads==32 && maps==32);
    setup(true,fw,base,127,0,1,4);
    init();
    assert(!window_admitted && !count && !maps);
    for (unsigned i=0; i<22; i++) {
        setup(true,fw,base,127,1,1,4);
        struct os_memory_descriptor d={.type=OS_MEMORY_AVAILABLE,.physical_start=base,
                                       .pages=1};
        switch (i) {
        case 0: slots[0].bus=1; break;
        case 1: slots[0].device=0x14; break;
        case 2: slots[0].device=0x19; break;
        case 3: slots[0].vendor_id++; break;
        case 4: slots[0].device_id++; break;
        case 5: slots[0].subclass++; break;
        case 6: slots[0].prog_if++; break;
        case 7: header=0; break;
        case 8: ptr=0x54; break;
        case 9: fault_host=true; break;
        case 10: inv.cached=false; break;
        case 11: deny=true; break;
        case 12: mcfg[9]^=1; break;
        case 13: mcfg[52]=1; seal(mcfg,60,9); break;
        case 14: mcfg[54]=1; seal(mcfg,60,9); break;
        case 15: boot.framebuffer.base=base; break;
        case 16: boot.image_base=base+0x07fff000; break;
        case 17: boot.descriptor_count=1; boot.memory_map=&d; break;
        case 18: fail_map=true; break;
        case 19: fault_ecam=true; break;
        case 20: desync=true; break;
        case 21: fault_id=true; break;
        }
        init();
        assert(!window_admitted && count==0 && !ext_reads);
        assert(maps==(i>=18 && i<=20));
    }
}

static void access_matrix(enum os_firmware fw, uint32_t base) {
    struct os_pcie_caps_v1 caps;
    for (unsigned i=0; i<10; i++) {
        setup(true,fw,base,127,1,2,4);
        init();
        assert(count==1 && window_admitted && maps==1);
        switch (i) {
        case 0: port_cap &= ~(15u<<20); break; // Both config paths change together.
        case 1: port_cap=0x40010; break; // Version 4, type 0.
        case 2: port_cap &= ~(15u<<16); break;
        case 3: header=0; break;
        case 4: fault_host=true; break;
        case 5: guest=false; break;
        case 6: fault_id=true; break;
        case 7: fault_ecam=true; break;
        case 8: desync=true; break;
        case 9: drop_after=true; break; // Change during the actual extended read.
        }
        uint32_t value=UINT32_MAX;
        assert(os_pcie_read32_v1(slots,0x100,&value)==OS_PCI_CAPS_UNAVAILABLE);
        assert(!value && ext_reads==(i==9));
        if (drop_after) port_cap=0x420010;
        memset(&caps,0xff,sizeof caps);
        assert(os_pcie_capabilities_v1(slots,&caps)==OS_PCI_CAPS_UNAVAILABLE);
        assert(!caps.count && !caps.entries[0].id && ext_reads==(i==9 ? 2u : 0u));
        assert(maps==1);
    }
    setup(true,fw,base,127,1,1,4);
    init();
    uint32_t offsets[]={0,0xfc,0x101,0xffd,0x1000,0x10100,UINT32_MAX};
    for (size_t i=0; i<sizeof offsets/sizeof *offsets; i++) {
        uint32_t value=UINT32_MAX;
        assert(os_pcie_read32_v1(slots,offsets[i],&value)==OS_PCI_CAPS_INVALID && !value);
    }
    assert(!ext_reads);
    ext_head=0x10010001; // self-link
    assert(os_pcie_capabilities_v1(slots,&caps)==OS_PCI_CAPS_MALFORMED && !caps.count);
    ext_head=0;
    assert(os_pcie_capabilities_v1(slots,&caps)==OS_PCI_CAPS_OK && !caps.count);
    assert(ext_reads==2 && maps==1);
}
#endif

int main(void) {
    demo();
#ifdef EXPECT_OLD
    printf("BASELINE known defects reproduced: %u setups (expected failures)\n",runs);
#else
    for (int i=0; i<2; i++) {
        enum os_firmware fw=i ? OS_FIRMWARE_UEFI : OS_FIRMWARE_BIOS;
        uint32_t base=i ? 0xe0000000 : 0xf0000000;
        unsigned before=runs;
        window_matrix(fw,base);
        port_matrix(fw,base);
        access_matrix(fw,base);
        printf("PASS %s simulated ACPI+config, %u setups, VM roots=32/0, 16x16 versions/types, live drift pre/post, Q35 last page 0xeffff000\n",
               i ? "UEFI" : "BIOS",runs-before);
    }
    printf("PASS total setups=%u; HOST SYNTHETIC ONLY\n",runs);
#endif
    return 0;
}
