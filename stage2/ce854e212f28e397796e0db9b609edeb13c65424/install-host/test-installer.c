/* Build from this directory against the repository checkout (see README).
 * All mocked disk traffic is confined to a static zeroed memory buffer. */
#include <os/install_io.h>
#include <os/install.h>
#include <assert.h>
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
static uint8_t disk[OS_INSTALL_SECTORS][512];
static unsigned fail_at, writes, last_progress, active, committed, cancelled, marked;
const uint8_t os_install_pe[110193] = {'M','Z', [110192]=0x7f};
const uint32_t os_install_pe_size = sizeof os_install_pe;
const uint8_t os_install_mbr[512] = {0xfa,0xea};
const uint8_t os_install_stage2[32*512] = {0x88,0x22};

static void clear(void) {
    writes = last_progress = active = committed = cancelled = 0;
}
uint64_t os_target_stamp(void) {return 1234;}
bool os_target_available(void) { return marked && !active && !committed; }
bool os_target_begin(void) {
    assert(marked && !active);
    active = 1;
    return true;
}
bool os_target_write(uint32_t lba, const uint8_t p[512]) {
    assert(active && !committed);
    assert(lba && lba < OS_INSTALL_SECTORS && lba != 34 && lba != 35);
    if (++writes == fail_at) return false;
    memcpy(disk[lba],p,512);
    return true;
}
bool os_target_commit(const uint8_t p[512]) {
    assert(active && !committed && last_progress == 95);
    if (++writes == fail_at) return false;
    memcpy(disk[0],p,512);
    committed = 1;
    active = 0;
    return true;
}
void os_target_cancel(void) {
    assert(active && !committed);
    active = 0;
    cancelled = 1;
}
static void progress(void *context,unsigned pc) {
    assert(!os_install_bind_v1(NULL) && !os_install_available_v1());
    assert(context == disk && pc <= 100 && (pc == 0 || pc > last_progress));
    assert(pc != 100 || committed);
    last_progress = pc;
}
int main(void) {
    const struct os_install_io_v1 provider = {
        OS_INSTALL_IO_ABI, sizeof provider, os_target_stamp, os_target_available,
        os_target_begin, os_target_write, os_target_commit, os_target_cancel
    };
    assert(!os_install_available_v1() && !os_install_bind_v1(NULL));
    struct os_install_io_v1 bad = provider;
    bad.abi++;
    assert(!os_install_bind_v1(&bad));
    bad = provider;
    bad.size--;
    assert(!os_install_bind_v1(&bad));
    bad = provider;
    bad.write = NULL;
    assert(!os_install_bind_v1(&bad));
    assert(os_install_bind_v1(&provider) && !os_install_bind_v1(NULL));
    assert(!os_install_available_v1() && os_install_bind_v1(&provider));
    puts("Installer IO v1: missing/invalid/incomplete/short provider and detach PASS");
    for (unsigned mode = 0; mode < 2; ++mode) {
        clear();
        marked = 0;
        memset(disk,0,sizeof disk);
        assert(!os_install_available_v1() && !os_install_run_v1(mode,progress,disk));
        marked = 1;
        assert(!os_install_run_v1(mode,NULL,disk) && !writes);
        fail_at = 0;
        assert(os_install_run_v1(mode,progress,disk) && committed && last_progress == 100);
        assert(!os_install_available_v1());
        assert(!memcmp((const uint8_t *)disk+4131*512,os_install_pe,sizeof os_install_pe));
        assert(disk[0][510]==0x55 && disk[0][511]==0xaa);
        assert(disk[0][446]==(mode ? 0:0x80) && disk[0][450]==(mode ? 0xee:0x0c));
        assert(disk[0][0]==(mode ? 0:0xfa) && disk[1][0]==(mode?'E':0x88));
        assert(!memcmp(disk[4128],mode ? "EFI        " : "KERNEL  BIN",11));
        FILE *f = fopen(mode ? "uefi.fat" : "legacy.fat","wb");
        assert(f && fwrite(disk[2048],512,126976,f)==126976 && !fclose(f));
        if(mode) {
            f = fopen("gpt-head.bin","wb");
            assert(f && fwrite(disk[0],512,34,f)==34 && !fclose(f));
            f = fopen("gpt-tail.bin","wb");
            assert(f && fwrite(disk[OS_INSTALL_SECTORS-33],512,33,f)==33 && !fclose(f));
        }
        unsigned count = writes;
        for (fail_at = 1; fail_at <= count; ++fail_at) {
            clear();
            assert(!os_install_run_v1(mode,progress,disk));
            assert(!committed && !active && cancelled && last_progress < 100);
        }
        printf("%s: marker gate, success, single boot choice and %u fault paths PASS\n",
               mode?"UEFI":"Legacy",count);
    }
}
