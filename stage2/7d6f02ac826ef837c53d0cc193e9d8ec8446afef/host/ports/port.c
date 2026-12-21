/* Run in the matching source checkout, not linked into the kernel:
 * gcc -I. -Iinclude -Wall -Wextra -Werror -std=c17 -fsanitize=undefined -O2 port.c -o /tmp/port && /tmp/port
 * A hosted command completion fixture only; real discovery, DMA and media
 * are exercised in separate dual-firmware QEMU tests. */
#include <assert.h>
#include <stdio.h>
#include <string.h>
#include "src/arch/x86_64/ahci.c"

static uint32_t regs[32], cfg[64];
static uint16_t id[256];
static uint64_t ticks, blocks_read;
static unsigned ncmd, nwrites;
static int timeout, short_read, fail_at = -1;
static uint8_t media[1027][512];
static struct port *const d = ports;
static uint32_t pending_sig;
size_t os_pci_walk(os_pci_visit fn, void *x) { (void)fn; (void)x; return 0; }
bool os_x86_map_mmio_page_v1(uint32_t p) { (void)p; return false; }
void os_pci_set_command(const struct os_pci_function *f, uint16_t v) {(void)f; cfg[1]=v;}
uint32_t os_pci_read32(const struct os_pci_function *f,uint8_t r) { (void)f; return cfg[r/4]; }
void os_log(const char *s) { (void)s; }
void os_log_uint(uint64_t v) { (void)v; }
uint64_t os_ticks(void) {
    ++ticks;
    if (pending_sig && (regs[CMD] & FRE)) regs[SIG]=pending_sig;
    if (!(regs[CI]&1) || timeout) return ticks;
    ++ncmd;
    const uint8_t *fis = d->table.fis;
    assert(fis[0]==0x27 && fis[1]==0x80);
    const uint8_t op=fis[2];
    const bool write=(op==WRITE_EXT || op==WRITE_DMA);
    const bool has_data=(op!=FLUSH && op!=FLUSH_EXT);
    assert(d->slots->flags==(uint32_t)(5|(has_data ? 65536 : 0)|(write ? 64 : 0)));
    assert(d->slots->table==(uintptr_t)&d->table);
    assert(d->table.address==(uintptr_t)d->data);
    const unsigned bytes=has_data ? d->table.byte_count + 1 : 0;
    assert(bytes<=sizeof d->data);
    if (op==IDENTIFY) {
        assert(bytes==512 && !fis[12]);
        memcpy(d->data,id,512);
    } else if (has_data) {
        const unsigned lba=fis[4]+((unsigned)fis[5]<<8)+((unsigned)fis[6]<<16);
        unsigned count=fis[12]+((unsigned)fis[13]<<8);
        if (!count && !d->ext) count=256;
        assert(lba+count<=1027 && bytes==count*512);
        if (write) {
            assert(count==1);
            memcpy(media[lba],d->data,512);
            ++nwrites;
        } else {
            memcpy(d->data,media[lba],bytes);
            blocks_read+=count;
            if (fail_at>=0 && (int)lba>=fail_at) regs[IS]=1u<<30;
        }
    }
    d->slots->transferred=short_read && bytes ? bytes-1 : bytes;
    regs[CI]=0;
    return ticks;
}

static void setup(bool ext) {
    found=1;
    memset(d,0,sizeof *d);
    memset(regs,0,sizeof regs);
    memset(id,0,sizeof id);
    memset(media,0,sizeof media);
    d->online=true;
    d->regs=regs;
    d->abar=cfg[9]=0xfe000000;
    cfg[1]=PCI_MEMORY|PCI_MASTER;
    regs[SSTS]=0x103;
    regs[SIG]=ATA_SIG;
    regs[CMD]=ST|FRE;
    regs[CLB]=(uintptr_t)d->slots;
    regs[CLBU]=(uintptr_t)d->slots>>32;
    regs[FB]=(uintptr_t)d->received;
    regs[FBU]=(uintptr_t)d->received>>32;
    id[49]=0x300;
    id[83]=ext?0x7400:0x5000;
    id[ext?100:60]=1027;
    id[27]=0x5841; id[28]=0x4441; id[29]=0x2020;
    id[10]=0x4321;
    timeout=short_read=ncmd=nwrites=blocks_read=0;
    fail_at=-1;
}

int main(void) {
    setup(1); regs[CMD]=0; regs[SIG]=UINT32_MAX; pending_sig=0x101;
    assert(discover_ata(regs,true) && !(regs[CMD] & (FRE|ST)));
    regs[SIG]=0; pending_sig=0xeb140101;
    assert(!discover_ata(regs,true) && !(regs[CMD] & (FRE|ST)));
    regs[SIG]=UINT32_MAX; pending_sig=0;
    assert(!discover_ata(regs,true) && !(regs[CMD] & (FRE|ST)));
    assert(!ncmd);
    puts("Late ATA signature accepted, optical and no signature rejected without issuing commands PASS");
    for(int ext=0; ext<2; ++ext) {
        setup(ext); assert(identify(d,false));
        assert(d->disk.sectors==1027 && !strcmp("XADA",d->disk.model));
        assert(d->ext==(bool)ext && d->flush==(ext ? FLUSH_EXT : FLUSH));
        uint8_t data[512]={7},copy[512];
        assert(os_ahci_blank_v1(0) && blocks_read==1027);
        assert(os_ahci_write_v1(0,1026,data) && nwrites==1);
        assert(os_ahci_flush_v1(0) && !os_ahci_blank_v1(0) && blocks_read==2054);
        assert(os_ahci_read_v1(0,1026,1,copy) && !memcmp(data,copy,sizeof data));
        const unsigned n=ncmd;
        assert(!os_ahci_write_v1(1,1,data) && !os_ahci_write_v1(0,1027,data));
        assert(!os_ahci_write_v1(0,UINT64_MAX,data) && !os_ahci_write_v1(0,0,NULL));
        assert(!os_ahci_read_v1(0,1026,2,copy) && !os_ahci_read_v1(0,1,0,copy));
        assert(!os_ahci_read_v1(0,0,65,copy) && !os_ahci_read_v1(0,0,1,NULL));
        assert(ncmd==n);
        printf("LBA%d: IDENTIFY, capacity, model, DMA round trip, FLUSH, non-aligned full scan, last LBA protection and range rejection PASS\n",ext?48:28);
    }
    setup(1); id[106]=0x5000; assert(!identify(d,false) && !d->online);
    setup(1); id[83]=0x4400; assert(identify(d,false) && !d->disk.supports_flush);
    assert(!os_ahci_write_v1(0,1,media[0]) && !os_ahci_blank_v1(0) && !os_ahci_flush_v1(0));
    setup(1); id[100]=0; assert(!identify(d,false));
    setup(1); id[49]=0; assert(!identify(d,false));
    puts("4Kn, missing FLUSH, zero capacity and non-DMA rejection PASS");
    setup(1); assert(identify(d,false)); ++id[10];
    assert(!os_ahci_same_v1(0) && !d->online);
    setup(1); assert(identify(d,false)); ++cfg[9];
    assert(!os_ahci_write_v1(0,0,media[0]) && !nwrites && !d->online);
    setup(1); assert(identify(d,false)); regs[IS]=1<<22;
    assert(!os_ahci_write_v1(0,0,media[0]) && !nwrites && !d->online);
    puts("ATA serial mismatch, changed PCI BAR and PHY change quarantine PASS");
    setup(1); assert(identify(d,false)); timeout=1; assert(!os_ahci_flush_v1(0) && !d->online);
    setup(1); assert(identify(d,false)); short_read=1; assert(!os_ahci_read_v1(0,1,1,media[0]) && !d->online);
    setup(1); assert(identify(d,false)); fail_at=1024; assert(!os_ahci_blank_v1(0) && !d->online);
    assert(!os_ahci_write_v1(0,0,media[0]) && !nwrites);
    puts("Timeout, short completion, last chunk fault and post-failure write rejection PASS");
}
