"""Synthesize a PE fixture and non-executing boot records. Run on a Linux host:
python3 test_upgrade_slots.py /path/to/MeridianOS
Requires a C17 compiler and POSIX cksum. Never opens a disk device.
"""
from pathlib import Path
import subprocess as sp
import sys
import struct
import tempfile

root=Path(sys.argv[1]).resolve()
pe=bytearray(1024)
def word(at,v):struct.pack_into("<H",pe,at,v)
def dword(at,v):struct.pack_into("<I",pe,at,v)
word(0,0x5a4d); dword(60,64); dword(64,0x4550); word(68,0x8664); word(70,1)
word(84,240);word(88,0x20b);word(156,10)
pe[328:334]=b'.rdata';dword(344,512);dword(348,512);dword(364,0x40000040)
banner=b'Meridian OS | x86-64 | v0.1.9\n\0'
pe[512:512+len(banner)]=banner
def checksum(blob):
    return int(sp.check_output(['cksum'],input=blob).split()[0])
def carray(blob):
    return '{'+','.join(str(b) for b in blob)+'}'
with tempfile.TemporaryDirectory() as path:
    p=Path(path)
    (p/'os_build_version.h').write_text('#define OS_BUILD_VERSION "v0.1.9"\n')
    source='''
#include <string.h>
#include <stdio.h>
#include <assert.h>
#define OS_INSTALL_LBA 4131
#define OS_LIVE_INSTALLER
#include "src/boot/install.c"
const uint32_t os_install_pe_size=1024;
const uint8_t os_install_mbr[512]={1}, os_install_stage2[16384]={1};
const uint8_t os_upgrade_mbr[2][512]={{2},{3}}, os_upgrade_stage2[2][16384]={{2},{3}};
const uint8_t os_install_pe[]='''+carray(pe)+''';
const uint32_t os_upgrade_checksums[5]='''+carray([checksum(pe)]+[checksum(bytes([s])+bytes(n-1)) for n in (512,16384) for s in (2,3)])+''';
static uint8_t disk[12400][512];
static unsigned fault, steps, active, first, next, calls;
static bool fail_after, armed, efi;
static unsigned address(unsigned id) {return ROOT+cluster[id]-2;}
static bool read_blocks(uint32_t lba, uint32_t n, uint8_t *p) {
    assert(lba+n<=12400);memcpy(p,disk[lba],n*512);return true;
}
static bool put_initial(uint32_t lba,const uint8_t *p) {
    assert(lba<12400);memcpy(disk[lba],p,512);return true;
}
static bool put_block(uint32_t lba,const uint8_t *p) {
    assert(armed && lba<12400);
    unsigned row=FIRST_FAT+cluster[next]/128;
    assert((!efi && (!lba || (lba>=first && lba<first+32))) ||
           lba==PART+1 || lba==PART+7 || lba==ROOT+(efi?2:0) ||
           (lba>=row && lba<row+16) || (lba>=row+FAT_SECTORS && lba<row+FAT_SECTORS+16) ||
           (lba>=address(next) && lba<address(next)+2));
    ++calls;
    if (++steps==fault && !fail_after) return false;
    put_initial(lba,p);
    return steps!=fault;
}
static bool flush(void){assert(armed);return ++steps!=fault;}
static bool arm(bool mode,uint32_t selected) {
    assert(efi==mode && selected==cluster[next]); armed=true;return true;
}
static enum os_install_result_v1 open_slot(const struct os_install_disk_v1 *d){
    (void)d; assert(!armed); return OS_INSTALL_OK;
}
static void close_slot(void){armed=false;}
static void progress(void *ctx, unsigned n){(void)ctx;(void)n;}
static struct os_install_io_v1 io={
    .abi=1,.size=sizeof io,.write=put_initial,.upgrade_open=open_slot,.upgrade_read=read_blocks,
    .upgrade_arm=arm,.upgrade_write=put_block,.upgrade_flush=flush,.upgrade_close=close_slot};
static const struct os_install_disk_v1 d={.ordinal=1,.state=OS_INSTALL_DISK_PROTECTED};
static enum os_install_result_v1 probe(struct os_upgrade_plan_v1 *plan){
    return os_upgrade_probe_v1(&d,plan);
}
static enum os_install_result_v1 run_plan(struct os_upgrade_plan_v1 *plan){
    return os_upgrade_run_v1(plan,progress,NULL);
}
static void choose(unsigned id) {
    active=id; next=id==SLOT_B?SLOT_C:SLOT_B; first=next==SLOT_B?128:160;
}
static void seed(void) {
    steps=fault=calls=0; choose(SLOT_A);
    memset(disk,0,sizeof disk);
    partition_record(disk[0],efi,OS_INSTALL_DATA_SECTORS);
    assert(format_volume(PART,efi) && populate(efi));
    disk[address(SLOT_A)+1][28]='8';
}
static void assert_loaded(unsigned id) {
    struct boot_snapshot snap={0}; struct os_upgrade_plan_v1 p={0};
    enum os_install_result_v1 result=inspect_boot(&p,&snap);
    assert(snap.active==id);
    assert(result==(id==active ? OS_INSTALL_OK : OS_INSTALL_NOT_NEWER));
    assert(!strcmp(p.current,id==active?"v0.1.8":"v0.1.9"));
}
static void validate(void) {
    struct os_upgrade_plan_v1 p;
    seed();
    assert(probe(&p)==OS_INSTALL_OK && !strcmp(p.current,"v0.1.8") &&
            !strcmp(p.target,"v0.1.9") && p.uefi==efi);
    disk[address(SLOT_A)][400]^=1;
    assert(run_plan(&p)==OS_INSTALL_CHANGED && calls==0);
    disk[address(SLOT_A)][400]^=1;
    disk[address(SLOT_A)+1][28]='x';
    assert(probe(&p)==OS_INSTALL_UNKNOWN_VERSION && calls==0);
    disk[address(SLOT_A)+1][28]='8';
    disk[ROOT][320]='z'; assert(probe(&p)==OS_INSTALL_PROTECTED && calls==0);
    seed();disk[FIRST_FAT+FAT_SECTORS][20]=7;
    assert(probe(&p)==OS_INSTALL_PROTECTED && calls==0);
    seed();assert(probe(&p)==OS_INSTALL_OK && run_plan(&p)==OS_INSTALL_OK);
    const unsigned count=steps;
    assert_loaded(SLOT_B);
    assert(probe(&p)==OS_INSTALL_NOT_NEWER);
    const unsigned last=efi?count-1:count-1;
    for(unsigned staging=0;staging<3;++staging) {
        for(unsigned i=1;i<=count;++i)for(unsigned after=0;after<=1;++after) {
            seed();
            for(unsigned j=0;j<staging;++j){
                assert(probe(&p)==OS_INSTALL_OK && run_plan(&p)==OS_INSTALL_OK);
                choose(next);disk[address(active)+1][28]='8';
            }
            uint8_t old[1024];memcpy(old,disk[address(active)],sizeof old);
            assert(probe(&p)==OS_INSTALL_OK);
            steps=0;fault=i;fail_after=after;
            enum os_install_result_v1 r=run_plan(&p);
            assert(r==(i>=last ? OS_INSTALL_COMMIT_UNCERTAIN : OS_INSTALL_IO_ERROR));
            assert(!memcmp(old,disk[address(active)],sizeof old));
            if (i<last || (i==last && !after)) {
                assert_loaded(active);fault=0;assert(probe(&p)==OS_INSTALL_OK && run_plan(&p)==OS_INSTALL_OK);
            }
            assert_loaded(next);
        }
    }
    printf("%s: %u write/barrier fault cases incl A->B, B->C, C->B; old bytes, reboot selector, retry OK\\n",
        efi?"UEFI":"BIOS",count*6);
}
int main(void){
    target=&io;
    assert(valid_version("v0.1.9") && !valid_version("dev") && !valid_version("v0.0.2junk"));
    assert(newer("v0.10.0","v0.9.99") && !newer("v0.01.09","v0.1.9"));
    assert(newer("v99999999999999.0.0","v9999999999999.999.999"));
    efi=false;validate();
    efi=true;validate();
}
'''
    (p/'t.c').write_text(source)
    sp.run(['cc','-O2','-std=c17','-Wall','-Wextra','-Werror','-I'+str(root/'include'),'-I'+str(root),'-I'+str(p),str(p/'t.c'),'-o',str(p/'t')],check=True)
    sp.run([str(p/'t')],check=True)
