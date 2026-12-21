/* Archive-only host fixture. Does not execute guest reset or I/O instructions. */
#include <assert.h>
#include <stdio.h>
#include <string.h>
#include <os/x86_power.h>
#include "uefi.c"

enum { RSDP = 128, ROOT = 256, FADT = 512, DSDT = 1024 };
static uint8_t mem[2048];
static size_t checks;

static const uint8_t *view(const void *ctx, uint64_t address, size_t n) {
    (void)ctx;
    return address < sizeof mem && n <= sizeof mem - address ? mem + address : NULL;
}

static void put(size_t i, uint64_t v, size_t n) {
    while (n--) { mem[i++] = (uint8_t)v; v >>= 8; }
}

static void fix(size_t i, size_t n, size_t checksum) {
    uint8_t sum = 0;
    mem[i + checksum] = 0;
    for (size_t j = 0; j < n; ++j) sum += mem[i+j];
    mem[i + checksum] = (uint8_t)(0-sum);
}

static const uint8_t s5[] = {8,0x5c,'_','S','5','_',0x12,8,4,0x0a,5,0x0a,6,0,0};
static void fixture(bool extended) {
    memset(mem,0,sizeof mem);
    memcpy(mem+RSDP,"RSD PTR ",8);
    mem[RSDP+15] = extended ? 2 : 0;
    put(RSDP+16,extended ? 0 : ROOT,4);
    fix(RSDP,20,8);
    if (extended) {
        put(RSDP+20,36,4);
        put(RSDP+24,ROOT,8);
        fix(RSDP,36,32);
    }
    memcpy(mem+ROOT, extended ? "XSDT" : "RSDT",4);
    size_t root_size = extended ? 44 : 40;
    put(ROOT+4,root_size,4);
    put(ROOT+36,FADT,extended ? 8 : 4);
    fix(ROOT,root_size,9);
    memcpy(mem+FADT,"FACP",4);
    put(FADT+4,extended ? 244 : 116,4);
    put(FADT+48,0xb2,4); mem[FADT+52] = 0xf1;
    put(FADT+64,0x404,4); mem[FADT+89]=2;
    if (extended) {
        put(FADT+140,DSDT,8);
        for (size_t i = 0; i < 2; ++i) {
            size_t gas = FADT+172+12*i;
            mem[gas]=1;mem[gas+1]=16;mem[gas+3]=2;
            put(gas+4,0x814+i*2,8);
        }
    } else put(FADT+40,DSDT,4);
    fix(FADT,extended ? 244 : 116,9);
    memcpy(mem+DSDT,"DSDT",4);
    put(DSDT+4,80,4);
    memcpy(mem+DSDT+36,s5,sizeof s5);
    fix(DSDT,80,9);
}

static void check(bool ok, uint16_t a, uint16_t b) {
    struct os_acpi_power_v1 power = {0};
    assert(os_x86_acpi_power_v1(&power,view,NULL,RSDP) == ok);
    assert(power.pm1a == a && power.pm1b == b);
    if (ok) assert(power.type_a == 5 && power.type_b == 6 && power.enable == 0xf1);
    ++checks;
}

static bool map_ok(uint64_t *root, uint64_t start, uint64_t end, bool code, bool uncached) {
    assert(end - start == OS_PAGE_SIZE && !uncached);
    assert(code == (*root == 1)); ++*root;
    return true;
}
static bool reject_map(uint64_t *root, uint64_t start, uint64_t end, bool code, bool uncached) {
    (void)root;(void)start;(void)end;(void)code;(void)uncached;return false;
}

static void set_crc(struct efi_runtime_services *rt) {
    rt->header.crc32 = 0;
    uint32_t crc = UINT32_MAX;
    for (size_t i=0;i<sizeof *rt;++i) {
        uint8_t b = ((const uint8_t *)rt)[i];
        for (size_t j=0;j<8;j++,b>>=1)
            crc = (crc >> 1) ^ ((crc ^ b) & 1 ? 0xedb88320 : 0);
    }
    rt->header.crc32 = ~crc;
}
static void runtime_checks(void) {
    static _Alignas(4096) struct efi_runtime_services rt;
    static _Alignas(4096) uint8_t image[4096];
    runtime_address = (uintptr_t)&rt;
    struct efi_memory_descriptor d[2] = {
        {.physical_start=runtime_address,.pages=1,.type=6,.attributes=EFI_MEMORY_RUNTIME | 8},
        {.physical_start=(uintptr_t)image,.pages=1,.type=5,.attributes=EFI_MEMORY_RUNTIME | 8}
    };
    descriptor_stride = sizeof *d; map_size_bytes = sizeof d;
    memcpy(map_buffer,d,sizeof d);
    rt.header.signature = UINT64_C(0x56524553544e5552);
    rt.header.size = sizeof rt;
    rt.reset_system = (efi_reset_system)(uintptr_t)image;
    set_crc(&rt);
    uint64_t r = 0;
    os_uefi_map_power_v1(&r,map_ok);
    assert(r == 2 && reset == rt.reset_system); ++checks;
    reset=NULL; r=0;
    os_uefi_map_power_v1(&r,reject_map); assert(!reset); ++checks;
    rt.reset_system = (efi_reset_system)runtime_address; set_crc(&rt);
    os_uefi_map_power_v1(&r,map_ok); assert(!reset); ++checks;
    r=0;rt.reset_system = (efi_reset_system)(uintptr_t)image;
    rt.header.signature ^= 1; set_crc(&rt);
    os_uefi_map_power_v1(&r,map_ok); assert(!reset); ++checks;
    rt.header.signature ^= 1; set_crc(&rt);
    rt.header.crc32 ^= 1;
    os_uefi_map_power_v1(&r,map_ok); assert(!reset); ++checks;
    rt.header.size = OS_PAGE_SIZE+1;
    os_uefi_map_power_v1(&r,map_ok); assert(!reset); ++checks;
    rt.header.size = sizeof rt; set_crc(&rt);
    d[1].pages=0; memcpy(map_buffer,d,sizeof d);
    os_uefi_map_power_v1(&r,map_ok); assert(!reset); ++checks;
    d[1].pages=UINT64_MAX; memcpy(map_buffer,d,sizeof d);
    os_uefi_map_power_v1(&r,map_ok); assert(!reset); ++checks;
    d[1].pages=1;
    d[1].attributes |= 0x4000; memcpy(map_buffer,d,sizeof d);
    os_uefi_map_power_v1(&r,map_ok); assert(!reset); ++checks;
    d[1].attributes &= ~0x4000; d[0].attributes = 8; memcpy(map_buffer,d,sizeof d);
    os_uefi_map_power_v1(&r,map_ok); assert(!reset); ++checks;
}

int main(void) {
    fixture(false); check(true,0x404,0);
    fixture(true); check(true,0x814,0x816);
    const size_t bad[] = {RSDP+8,RSDP+32,ROOT+9,FADT+9,DSDT+9};
    for(size_t i=0;i<sizeof bad/sizeof *bad;++i) {
        fixture(true); mem[bad[i]] ^= 1; check(false,0,0);
    }
    fixture(true); put(FADT+140,UINT64_MAX-5,8); fix(FADT,244,9); check(false,0,0);
    fixture(true); mem[FADT+172]=0; fix(FADT,244,9); check(false,0,0);
    fixture(true); mem[FADT+89]=4; fix(FADT,244,9); check(false,0,0);
    fixture(true); put(FADT+176,0x123456,8); fix(FADT,244,9); check(false,0,0);
    fixture(true); put(FADT+112,1<<20,4); fix(FADT,244,9); check(false,0,0);
    fixture(true); memcpy(mem+DSDT+55,s5,sizeof s5); fix(DSDT,80,9); check(false,0,0);
    fixture(true); mem[DSDT+36+7]=0x3f; fix(DSDT,80,9); check(false,0,0);
    fixture(true); mem[DSDT+36+10]=8; fix(DSDT,80,9); check(false,0,0);
    fixture(true); mem[DSDT+36+9]=0x60; fix(DSDT,80,9); check(false,0,0);
    for (size_t n=0;n<13;n++) {
        fixture(true);put(DSDT+4,36+n,4);fix(DSDT,36+n,9);check(false,0,0);
    }
    printf("PASS: %zu ACPI checks (RSDT, XSDT, PM1b, table corruption, truncated AML, invalid ports).\n",checks);
    runtime_checks();
    printf("PASS: %zu total checks including UEFI code/data bounds, mapping failure, invalid entry, XP, overflow, CRC and signature.\n",checks);
}
