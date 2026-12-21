/* Fake transport only. Exercise both real installer and block policy;
 * no real PCI/device I/O, boot code, or data payload in this fixture. */
#include <assert.h>
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include "src/arch/x86_64/virtio_blk.c"

const uint8_t os_install_pe[1024] = { 'M', 'Z' };
const uint32_t os_install_pe_size = sizeof os_install_pe;
const uint8_t os_install_mbr[512] = { 0x90 };
const uint8_t os_install_stage2[32 * 512] = { 0x42 };

size_t os_pci_walk(os_pci_visit visit, void *ctx) { (void)visit; (void)ctx; return 0; }
uint32_t os_pci_read32(const struct os_pci_function *pci, uint8_t reg) {
    (void)pci; (void)reg; abort();
}
void os_pci_set_command(const struct os_pci_function *pci, uint16_t cmd) {
    (void)pci; (void)cmd; abort();
}
void os_log(const char *s) { (void)s; }
void os_log_uint(uint64_t n) { (void)n; }
uint64_t os_ticks(void) { abort(); }

static struct { uint64_t lba; uint8_t data[512]; } map[128];
static unsigned used, writes, flushes, progress, checked, isolated, scans;
static uint64_t n = 20971520; /* 10 GiB */
static const char *scenario;
#define IS(x) (strcmp(scenario, (x)) == 0)
static unsigned chosen;
static uint8_t *sector(uint64_t lba) {
    assert(lba < n);
    for (unsigned i = 0; i < used; ++i)
        if (map[i].lba == lba) return map[i].data;
    assert(used < sizeof map / sizeof map[0]);
    map[used].lba = lba;
    return map[used++].data;
}
unsigned os_ahci_probe_v1(struct os_ahci_disk_v1 *out, unsigned limit) {
    unsigned total = IS("overflow") ? 5 : chosen + 1;
    for (unsigned i = 0; i < total && i < limit; ++i)
        out[i] = (struct os_ahci_disk_v1) {
            .port = 2 * i + 3, .sectors = n, .supports_flush = !IS("no-flush"),
            .model = "SATA Test"
        };
    return total;
}
bool os_ahci_same_v1(unsigned index) {
    assert(index == chosen);
    return ++checked != 2 || !IS("swap");
}
bool os_ahci_read_v1(unsigned index, uint64_t lba, unsigned blocks, void *data) {
    assert(index <= chosen && blocks <= 64 && blocks);
    for (unsigned i = 0; i < blocks; ++i)
        memcpy((uint8_t *)data + 512 * i, sector(lba + i), 512);
    if (IS("readback") && writes && !flushes) *(uint8_t *)data ^= 1;
    return true;
}
bool os_ahci_write_v1(unsigned index, uint64_t lba, const void *data) {
    assert(index == chosen && scans == 1 && checked >= 2);
    assert(lba < 260096 || lba == n - 33 || lba == n - 1);
    if (!lba) assert(flushes == 1 && sector(35)[16] == 2);
    if (IS("read-only")) return false;
    memcpy(sector(lba), data, 512);
    ++writes;
    return true;
}
bool os_ahci_flush_v1(unsigned index) {
    assert(index == chosen);
    ++flushes;
    return !IS("flush-error");
}
void os_ahci_quarantine_v1(unsigned index) { assert(index == chosen); isolated = 1; }
bool os_ahci_blank_v1(unsigned index) {
    assert(index == chosen);
    ++scans;
    for (unsigned i = 0; i < used; ++i)
        if (memcmp(map[i].data, blank_sector, 512)) return false;
    return true;
}
static void tick(void *ctx, unsigned p) { (void)ctx; assert(p >= progress); progress = p; }

static void test(void) {
    if (IS("overflow-capacity")) n += 1ULL << 32;
    if (IS("small")) n = 262143;
    if (IS("minimum")) n = 262144;
    if (IS("maximum")) n = 134217728;
    if (IS("too-large")) n = 134217729;
    if (IS("decimal")) n = 10000000000ULL / 512;
    if (IS("tail")) sector(n - 1)[511] = 42;
    if (IS("middle")) sector(n / 2)[0] = 42;
    if (IS("second")) chosen = 1;
    if (IS("marked")) memcpy(sector(34), mark128, 512);
    assert(os_disk_init_v1() && os_install_bind_v1(os_target_interface_v1()));
    assert(!os_install_available_v1() && !os_language_save_v1(2));
    struct os_install_disk_v1 rows[4];
    unsigned count = os_install_list_v1(rows, 4);
    if (IS("overflow")) {
        assert(count == 5 && !writes && rows[0].state == OS_INSTALL_DISK_UNSUPPORTED);
        return;
    }
    assert(count == chosen + 1);
    struct os_install_disk_v1 disk = rows[chosen];
    assert(disk.sectors == n && disk.type == OS_INSTALL_DISK_AHCI && disk.port == 2 * chosen + 3);
    assert(!strcmp(os_disk_model_v1(&disk), "SATA Test"));
    bool reject = IS("marked") || IS("no-flush") || IS("small") || IS("too-large") || IS("overflow-capacity");
    assert((disk.state == OS_INSTALL_DISK_CANDIDATE) == !reject);
    if (IS("port")) ++disk.port;
    if (IS("stale")) ++disk.identity;
    if (IS("bounds")) {
        const struct os_install_io_v1 *raw = os_target_interface_v1();
        assert(raw->begin_selected(&disk));
        uint32_t no[] = {0, 34, 35, 2047, 129024, 133119, 260096, n / 2, n - 2, n, UINT32_MAX};
        for (unsigned i = 0; i < sizeof no / sizeof *no; ++i)
            assert(!raw->write(no[i], blank_sector));
        raw->cancel();
        assert(!writes && isolated);
        return;
    }
    bool gpt = !IS("mbr");
    bool ok = os_install_run_localized_v1(&disk, gpt, 2, tick, NULL);
    if (reject || IS("port") || IS("stale") || IS("tail") || IS("middle") || IS("swap")) {
        assert(!ok && !writes && !flushes && !progress);
        return;
    }
    if (IS("readback") || IS("flush-error") || IS("read-only")) {
        assert(!ok && progress < 100 && !sector(0)[510] && isolated);
        return;
    }
    assert(ok && writes > 10 && scans == 1 && progress == 100 && flushes == 2);
    assert(sector(0)[510] == 0x55 && sector(0)[511] == 0xaa);
    if (gpt) {
        assert(disk_u32(sector(0) + 458) == n - 1);
        assert(disk_u64(sector(n - 1) + 24) == n - 1);
        assert(disk_u64(sector(n - 1) + 72) == n - 33);
        assert(!memcmp(sector(n - 33), sector(2), 512));
    } else {
        assert(sector(0)[446] == 0x80 && disk_u32(sector(0) + 470) == 133120);
    }
    /* Re-run the real device classifier and mount gates on the mock disk. */
    local_disk = unit = &drives[chosen];
    unit->kind = UNRECOGNIZED;
    assert(probe_drive(chosen) && unit->kind == INSTALLED);
    if (IS("bad-gpt")) {
        sector(n - 1)[12] ^= 1;
        assert(!os_language_load_v1() && !os_data_interface_v1());
        return;
    }
    assert(os_language_load_v1() == 2 && os_language_save_v1(3) && os_language_load_v1() == 3);
    const struct os_data_io_v1 *io = os_data_interface_v1();
    uint64_t size;
    assert(io && io->device(&size) && size == 126976);
    uint8_t input[512] = { 13 }, output[512] = {0};
    assert(!io->write(0, input) && !io->write(31, input) && !io->write(size, input));
    assert(!io->read(UINT32_MAX, output) && !io->write(UINT32_MAX, input));
    assert(io->write(size - 1, input) && io->flush() && io->read(size - 1, output));
    assert(!memcmp(input, output, 512));
}
int main(int argc, char **argv) {
    assert(argc == 2);
    scenario = argv[1];
    test();
    printf("PASS %s sectors=%llu writes=%u flushes=%u\n", scenario, (unsigned long long)n, writes, flushes);
    return 0;
}
