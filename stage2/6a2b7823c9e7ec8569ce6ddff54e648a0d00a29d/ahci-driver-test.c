/* Host-only AHCI MMIO fixture. No real media, no VMware emulation.
 * Run in MeridianOS source root:
 * gcc -std=c17 -O2 -Wall -Wextra -Werror -fsanitize=address,undefined \
 *     -fno-sanitize-recover=all -I. -Iinclude /tmp/vmware-ahci-driver-test.c \
 *     -o /tmp/ahci-test && /tmp/ahci-test
 */
#include <assert.h>
#include <stdio.h>
#include <string.h>
#include <inttypes.h>
#include "src/arch/x86_64/ahci.c"

static volatile uint32_t regs[32];
static struct port *const d = &ports[0];
static uint8_t report[512], sample[64 * 512];
static const char vm[] = "VMware Virtual SATA Hard Drive";
static const uint64_t cap = 10u * 1024u * 2048u;
static uint64_t tick, seen_lba;
static unsigned issued, last_op, last_blocks, writes, stall;
static bool reject_burst, timeout, bad_prdbc, link_change, transient_busy;
static bool detached, zero_fill;
static unsigned wake;

uint32_t os_pci_read32(const struct os_pci_function *f, uint8_t reg) {
    if (detached) return UINT32_MAX;
    switch (reg) {
    case 0: return f->vendor_id | (uint32_t)f->device_id << 16;
    case 4: return PCI_MEMORY | PCI_MASTER;
    case 0x24: return d->abar;
    default: assert(!"unhandled PCI config read"); return 0;
    }
}
size_t os_pci_walk(os_pci_visit cb, void *context) {
    (void)cb; (void)context; assert(false); return 0;
}
void os_pci_set_command(const struct os_pci_function *f, uint16_t cmd) {
    (void)f; (void)cmd; assert(false);
}
bool os_x86_map_mmio_page_v1(uint32_t address) {
    (void)address; assert(false); return false;
}
void os_log(const char *s) { fputs(s, stdout); }
void os_log_hex(uint64_t n) { printf("0x%" PRIx64, n); }
void os_log_uint(uint64_t n) { printf("%" PRIu64, n); }

static void w16(unsigned i, uint16_t w) {
    report[2*i] = (uint8_t)w; report[2*i+1] = (uint8_t)(w >> 8);
}

static void seed(unsigned vendor, const char *name, uint64_t sectors, uint32_t legacy) {
    memset(d, 0, sizeof *d);
    memset(report, 0, sizeof report);
    for (unsigned i = 0; i < 32; ++i) regs[i] = 0;
    found = 1; d->online = true; d->regs = regs; d->abar = 0xe0000000;
    d->disk.pci = (struct os_pci_function){.bus=2, .device=2,
        .vendor_id=vendor,.device_id=0x77};
    regs[SSTS] = 0x103; regs[SIG] = ATA_SIG; regs[CMD] = ST | FRE;
    regs[CLB] = (uintptr_t)d->slots; regs[CLBU] = (uintptr_t)d->slots >> 32;
    regs[FB] = (uintptr_t)d->received; regs[FBU] = (uintptr_t)d->received >> 32;
    issued = last_op = last_blocks = writes = stall = wake = 0;
    reject_burst = timeout = bad_prdbc = link_change = transient_busy = false;
    detached = zero_fill = false;
    w16(49, 0x300); w16(83, 0x7400);
    w16(60, legacy); w16(61, legacy >> 16);
    for (unsigned i = 0; i < 4; ++i) w16(100+i, sectors >> (16*i));
    assert(strlen(name) < 40);
    for (unsigned i = 0; name[i]; ++i) report[54 + (i^1)] = name[i];
}

/* os_ticks() is invoked immediately after the CI doorbell and at each
 * bounded wait. Process the command synchronously; the driver still
 * builds all headers/FIS/PRDT and performs all its completion checks. */
uint64_t os_ticks(void) {
    ++tick;
    if (wake && (regs[CMD] & ICC) == ACTIVE && !--wake) {
        regs[CMD] &= ~ICC; regs[SSTS] = 0x103;
    }
    if (stall && !--stall) regs[TFD] = 0;
    if (!(regs[CI] & 1)) return tick;
    if (timeout) return tick;
    ++issued;
    const struct command_header *h = d->slots;
    const uint8_t *fis = d->table.fis;
    assert(regs[CI] == 1 && h->table == (uintptr_t)&d->table);
    assert(d->table.address == (uintptr_t)d->data);
    assert(fis[0] == 0x27 && fis[1] == 0x80 && (fis[7] & 0xf0) == 0xe0);
    last_op = fis[2];
    const bool ext = last_op == READ_EXT || last_op == WRITE_EXT;
    const bool writing = last_op == WRITE_EXT || last_op == WRITE_DMA;
    const bool flush = last_op == FLUSH || last_op == FLUSH_EXT;
    assert(last_op == IDENTIFY || last_op == READ_DMA || last_op == READ_EXT ||
           writing || flush);
    seen_lba = fis[4] | fis[5] << 8 | fis[6] << 16;
    if (ext) {
        assert(fis[7] == 0xe0);
        for (unsigned i = 0; i < 3; ++i) seen_lba |= (uint64_t)fis[8+i] << (24+8*i);
    } else {
        assert(!(fis[8] | fis[9] | fis[10] | fis[13]));
        seen_lba |= (uint64_t)(fis[7] & 15) << 24;
    }
    assert((h->flags & 0xffff) == (writing ? 0x45u : 5u));
    assert((h->flags >> 16) == (flush ? 0u : 1u));
    last_blocks = fis[12] | fis[13] << 8;
    if (flush || last_op == IDENTIFY) assert(!last_blocks && !seen_lba);
    if (last_op == IDENTIFY) last_blocks = 1;
    if (!flush && !ext && !last_blocks) last_blocks = 256;
    assert(flush || d->table.byte_count == 512*last_blocks-1);
    if (last_blocks > 1 && reject_burst) {
        regs[IS] |= 1u << 30; regs[TFD] = ERR; regs[CI] = 0;
        return tick;
    }
    if (last_op == IDENTIFY) memcpy(d->data, report, sizeof report);
    else if (writing) {
        assert(last_blocks == 1 && ((uint8_t*)d->data)[0] == sample[0]);
        ++writes;
    } else if (!flush) {
        for (unsigned i = 0; i < last_blocks; ++i)
            memset((uint8_t *)d->data+512*i, zero_fill ? 0 : (uint8_t)(seen_lba+i), 512);
    }
    d->slots[0].transferred = 512*last_blocks - (bad_prdbc ? 2 : 0);
    if (transient_busy) { regs[TFD] = BUSY; stall = 3; }
    if (link_change) regs[IS] |= 1u << 22;
    regs[CI] = 0;
    return tick;
}

static void layout(unsigned vendor, const char *model, unsigned step) {
    seed(vendor, model, cap, cap);
    reject_burst = step == 1;
    assert(identify(d, NULL) && d->disk.sectors == cap && d->disk.supports_flush);
    assert(d->single == (step == 1));
    assert(os_ahci_read_v1(0,34,1,sample) && os_ahci_read_v1(0,0,1,sample));
    assert(os_ahci_same_v1(0));
    unsigned before = issued;
    assert(os_ahci_read_v1(0,0,36,sample));
    assert(issued == before + (step == 1 ? 36 : 1));
    for (unsigned i = 0; i < 36; ++i) assert(sample[512*i] == i);
    before = issued;
    assert(os_ahci_read_v1(0,cap-33,33,sample));
    assert(issued == before + (step == 1 ? 33 : 1));
    assert(seen_lba + last_blocks == cap);
    assert(last_op == (step == 1 ? READ_DMA : READ_EXT));
    for (unsigned i = 0; i < 33; ++i)
        assert(sample[512*i] == (uint8_t)(cap-33+i));
    assert(os_ahci_read_v1(0,2048,1,sample) && os_ahci_read_v1(0,64,1,sample));
    before = issued;
    assert(!os_ahci_read_v1(0,cap-1,2,sample));
    assert(!os_ahci_read_v1(0,UINT64_MAX,1,sample));
    assert(!os_ahci_read_v1(0,0,65,sample) && !os_ahci_read_v1(0,0,0,sample));
    assert(!os_ahci_write_v1(0,cap,sample) && !writes && issued == before);
    transient_busy = true;
    assert(os_ahci_write_v1(0,cap-1,sample) && writes == 1 && seen_lba == cap-1);
    assert(last_op == (step == 1 ? WRITE_DMA : WRITE_EXT));
    assert(os_ahci_flush_v1(0) && last_op == FLUSH_EXT && !stall);
    printf("PASS: %s / vendor=%04x profile=%s; boot, re-identify, layout 36+33, "
           "bounds, transient BSY, write and flush\n",model,vendor,
           d->single ? "single DMA28" : "batched DMA48");
}

int main(void) {
    layout(0x8086,vm,1);
    layout(0x15ad,"Test ATA model",1);
    layout(0x8086,"Generic disk",0);

    seed(0x15ad,vm,cap,cap-1);
    assert(identify(d,NULL) && d->dma48 && d->single);
    assert(os_ahci_read_v1(0,cap-1,1,sample) && last_op == READ_EXT && seen_lba == cap-1);
    const uint64_t big = UINT64_C(0x123456789ab);
    seed(0x15ad,vm,big,0x0fffffff);
    assert(identify(d,NULL) && d->dma48 && d->single);
    assert(os_ahci_read_v1(0,big-1,1,sample) && last_op == READ_EXT && seen_lba == big-1);
    puts("PASS: unequal legacy capacity and large media retain full DMA48 address");

    seed(0x15ad,vm,100,100);
    reject_burst = zero_fill = true;
    assert(identify(d,NULL) && os_ahci_blank_v1(0) && issued == 103 && !writes);
    zero_fill = false;
    assert(!os_ahci_blank_v1(0) && d->online && !writes);
    puts("PASS: full scan stays single-sector, nonzero media not mistaken for blank");

    seed(0x8086,"Generic disk",cap,cap); reject_burst = true;
    assert(identify(d,NULL) && !os_ahci_read_v1(0,0,36,sample) && !d->online);
    puts("PASS: negative control: limited mock HBA rejects unprofiled 36-sector request");

    seed(0x15ad,vm,cap,cap); assert(identify(d,NULL)); bad_prdbc = true;
    assert(!os_ahci_write_v1(0,1,sample) && writes == 1 && !d->online);
    assert(!os_ahci_write_v1(0,1,sample) && writes == 1);
    puts("PASS: short DMA stops port; no write replay");

    seed(0x15ad,vm,cap,cap); assert(identify(d,NULL)); timeout = true;
    uint64_t start = tick;
    assert(!os_ahci_read_v1(0,34,1,sample) && !d->online);
    assert(tick - start >= 5*OS_TICKS_PER_SECOND && tick - start <= 6*OS_TICKS_PER_SECOND);
    puts("PASS: bounded pending CI timeout");

    seed(0x15ad,vm,cap,cap); assert(identify(d,NULL)); link_change = true;
    assert(!os_ahci_read_v1(0,0,36,sample) && !d->online && issued == 2);
    seed(0x15ad,vm,cap,cap); assert(identify(d,NULL)); report[20] ^= 1;
    bool changed = false;
    assert(!os_ahci_recheck_v1(0,&changed) && changed && !d->online);
    seed(0x15ad,vm,cap,cap); assert(identify(d,NULL)); detached = true;
    assert(!os_ahci_read_v1(0,34,1,sample) && !d->online && issued == 1);
    puts("PASS: link event, swapped serial and detached controller fail closed");

    seed(0x15ad,vm,cap,cap);
    assert(!keep_active(regs)); /* running */
    regs[CMD] = ALPE | ASP; regs[SSTS] = 0x203; regs[SCTL] = 0x20;
    wake = 2;
    assert(keep_active(regs) && !regs[CMD] && regs[SCTL] == 0x320);
    regs[SSTS] = 0x603; wake = 0;
    assert(!keep_active(regs)); /* stuck ICC wake */
    regs[CMD] = 0; regs[SSTS] = 0x103; regs[SIG] = 0xeb140101;
    assert(!keep_active(regs));
    puts("PASS: quiesced Partial wake, no COMRESET; stuck Slumber and ATAPI refused");
    return 0;
}
