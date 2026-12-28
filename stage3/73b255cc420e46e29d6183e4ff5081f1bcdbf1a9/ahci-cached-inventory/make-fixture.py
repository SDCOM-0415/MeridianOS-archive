from pathlib import Path
def clip(p, a, b):
    s=Path(p).read_text()
    i=s.index(a)
    return s[i:s.index(b,i+len(a))]
print(r'''
#include <assert.h>
#include <stddef.h>
#include <stdio.h>
#include <os/install.h>
struct hba { bool quarantined; };
struct port { bool online; struct hba *hba; };
struct pci { uint8_t bus,device,function; };
struct drive { struct pci pci; uint64_t reported_sectors,identity; uint8_t state,type,port,sata_index; };
static struct drive drives[OS_INSTALL_DISK_LIMIT], *unit, *transaction;
static bool editing;
static unsigned found, checks, checked_mask;
#if OS_AHCI
static struct port ports[OS_INSTALL_DISK_LIMIT];
static struct hba a,b;
static int retire_on=-1;
#endif
static enum os_install_result_v1 inspect_target(bool listing) {
    assert(listing && unit >= drives && unit < drives+OS_INSTALL_DISK_LIMIT);
    unsigned index=(unsigned)(unit-drives);
    ++checks;
    checked_mask |= 1u << index;
#if OS_AHCI
    if ((int)index == retire_on) {
        struct hba *h=ports[unit->sata_index].hba;
        h->quarantined=true;
        for(unsigned i=0;i<OS_INSTALL_DISK_LIMIT;++i)
            if(ports[i].hba==h)ports[i].online=false;
        return OS_INSTALL_IO_ERROR;
    }
#endif
    return OS_INSTALL_OK;
}
#if OS_AHCI
''')
print(clip('src/arch/x86_64/ahci.c', 'static struct port *get(', 'uint16_t os_ahci_cached_word106'))
print('#endif')
p='src/arch/x86_64/virtio_blk.c'
print(clip(p, '#if OS_AHCI\n/* A controller may have stopped', 'const char *os_disk_model_v1'))
print(clip(p, 'static uint32_t os_target_list(', 'static bool readable_metadata'))
print(r'''
static void capture(struct os_install_disk_v1 *out,uint32_t limit) {
    assert(os_disk_list_v1(out,limit)==found);
    for(unsigned i=0;i<found && i<limit && i<OS_INSTALL_DISK_LIMIT;++i) {
        assert(out[i].ordinal==i+1 && out[i].identity==drives[i].identity);
        assert(out[i].sectors==drives[i].reported_sectors && out[i].type==drives[i].type);
        assert(out[i].port==drives[i].port && out[i].bus==drives[i].pci.bus);
        assert(out[i].device==drives[i].pci.device && out[i].function==drives[i].pci.function);
    }
}
int main(void) {
    struct os_install_disk_v1 out[OS_INSTALL_DISK_LIMIT+1]={{0}};
    assert(!os_disk_list_v1(NULL,4));
#if OS_AHCI
    assert(!os_ahci_cached_online_v1(0) && !os_ahci_cached_online_v1(4));
#endif
    capture(out,4);
    assert(!out[0].ordinal);
    found=4;
    for(unsigned i=0;i<4;++i)
        drives[i]=(struct drive){.pci={2,i,0},.reported_sectors=262144+i,.identity=10+i,
            .state=OS_INSTALL_DISK_PROTECTED,.sata_index=i,
            .type=i==3 ? OS_INSTALL_DISK_VIRTIO : OS_INSTALL_DISK_AHCI,.port=i};
    drives[0].state=drives[3].state=OS_INSTALL_DISK_CANDIDATE;
#if OS_AHCI
    ports[0]=(struct port){true,&a}; ports[1]=(struct port){true,&a}; ports[2]=(struct port){true,&b};
#endif
    capture(out,4);
    assert(out[0].state==OS_INSTALL_DISK_CANDIDATE && out[1].state==OS_INSTALL_DISK_PROTECTED);
#if OS_AHCI
    a.quarantined=true;
    capture(out,4);
    assert(out[0].state==OS_INSTALL_DISK_ERROR && out[1].state==OS_INSTALL_DISK_ERROR);
    ports[0].online=ports[1].online=false;
#endif
    capture(out,4);
#if OS_AHCI
    assert(out[0].state==OS_INSTALL_DISK_ERROR && out[1].state==OS_INSTALL_DISK_ERROR);
#endif
    assert(out[2].state==OS_INSTALL_DISK_PROTECTED && out[3].state==OS_INSTALL_DISK_CANDIDATE);
    assert(os_target_list(out,4)==4);
#if OS_AHCI
    assert(checks==2 && checked_mask==12);
    assert(out[0].state==OS_INSTALL_DISK_ERROR && out[1].state==OS_INSTALL_DISK_ERROR);
#else
    assert(checks==4 && checked_mask==15);
#endif
    assert(drives[2].state==OS_INSTALL_DISK_PROTECTED && drives[3].state==OS_INSTALL_DISK_CANDIDATE);
#if OS_AHCI
    /* New independent fixture, not revival of the previous publication. */
    struct hba new_controller={0};
    ports[0]=ports[1]=ports[2]=(struct port){true,&new_controller}; retire_on=1;
    checks=checked_mask=0;
    assert(os_target_list(out,4)==4);
    assert(checks==3 && checked_mask==11); // the now-offline third candidate was never inspected
    assert(out[0].state==OS_INSTALL_DISK_ERROR && out[1].state==OS_INSTALL_DISK_ERROR &&
           out[2].state==OS_INSTALL_DISK_ERROR && out[3].state==OS_INSTALL_DISK_CANDIDATE);
    capture(out,4); assert(out[2].state==OS_INSTALL_DISK_ERROR && out[2].ordinal==3);
    drives[2].state=OS_INSTALL_DISK_READONLY;
    capture(out,4); assert(out[2].state==OS_INSTALL_DISK_ERROR);
#endif
    drives[0].state=OS_INSTALL_DISK_UNSUPPORTED; drives[1].state=OS_INSTALL_DISK_ERROR;
    out[2].ordinal=0;
    capture(out,2);
    assert(out[0].state==OS_INSTALL_DISK_UNSUPPORTED && out[1].state==OS_INSTALL_DISK_ERROR);
    assert(out[2].ordinal==0);
    transaction=&drives[3]; assert(os_disk_list_v1(out,4)==0); transaction=NULL;
    found=5;
    capture(out,5);
    for(unsigned i=0;i<4;++i)assert(out[i].state==OS_INSTALL_DISK_UNSUPPORTED);
    assert(out[4].ordinal==0);
    checks=0; assert(os_target_list(out,5)==5 && checks==0);
    puts("PASS AHCI snapshot, disk identity preserved, installer reprojects cached retirement");
}
''')
