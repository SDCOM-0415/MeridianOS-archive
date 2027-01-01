/* Linux-only, no native port accesses or real DMA. Include original request through completion. */
#define _POSIX_C_SOURCE 200809L
#include <stdint.h>
#include <stdio.h>
#include <assert.h>
#include <unistd.h>
#include <stdlib.h>
#include <fcntl.h>
#include <sys/stat.h>
#include <os/arch.h>
static uint8_t h_in8(uint16_t);
static uint32_t h_in32(uint16_t);
static void h_out8(uint16_t,uint8_t), h_out16(uint16_t,uint16_t);
#define os_in8 h_in8
#define os_in16(p) (abort(),(uint16_t)0)
#define os_in32 h_in32
#define os_out8 h_out8
#define os_out16 h_out16
#define os_out32(p,v) abort()
#include "src/arch/x86_64/virtio_blk.c"
static int fd;
static unsigned active;
static uint64_t token;
static _Alignas(4096) struct virtio_control ctl;
static _Alignas(4096) unsigned char scratch[32768];
static const struct os_pci_inventory_v1 devices={.count=1,.cached=true};
static const struct os_iommu_info_v1 mem={.direct=true};
const struct os_pci_inventory_v1 *os_pci_inventory_init_v1(void){return &devices;}
const struct os_iommu_info_v1 *os_iommu_query_v1(void){return &mem;}
struct os_pci_path_v1 os_pci_parent_v1(const struct os_pci_function *f){assert(f==&drives[0].pci);return (struct os_pci_path_v1){.kind=OS_PCI_ROOT_V1};}
size_t os_pci_walk(os_pci_visit visitor,void *ctx){visitor(&drives[0].pci,ctx);return 1;}
void os_pci_set_command(const struct os_pci_function *f,uint16_t v){assert(f==&drives[0].pci&&v==0);}
uint32_t os_pci_read32(const struct os_pci_function *f,uint8_t off){
    assert(f==&drives[0].pci);
    switch(off){case 0:return 0x10011af4;case 4:return PCI_MASTER|PCI_IO;case 8:return 0x01000000;
    case 0xc:return 0;case 0x10:return 0x1001;case 0x2c:return 0x00021af4;default:abort();}
}
static uint8_t h_in8(uint16_t p){assert(p==0x1000+STATUS);return READY;}
static void h_out8(uint16_t p,uint8_t v){assert(p==0x1000+STATUS&&v==0);}
static uint32_t h_in32(uint16_t p){
    switch(p-0x1000){case QUEUE_PFN:return 0x3000;case HOST_FEATURES:return BLK_F_RO;
    case CAPACITY:return 131072;case CAPACITY+4:return 0;default:abort();}
}
struct os_dma_mapping_v1 os_dma_map_v1(struct os_dma_device_v1 d,struct os_dma_buffer_v1 b,size_t off,size_t n,uint32_t dir){
    assert(!active&&d.owner==&drives[0]&&d.token==1&&b.cpu==scratch&&b.token==2);
    assert(!off&&n&&!(n%512)&&n<=sizeof scratch&&dir==OS_DMA_FROM_DEVICE_V1);
    active=n;
    return (struct os_dma_mapping_v1){.bus=0x4000000,.token=++token,.bytes=n,.direction=dir};
}
bool os_dma_unmap_v1(struct os_dma_device_v1 d,struct os_dma_buffer_v1 b,struct os_dma_mapping_v1 m){
    assert(d.owner==&drives[0]&&b.cpu==scratch&&m.token==token&&active==m.bytes&&m.bus==0x4000000&&m.direction==OS_DMA_FROM_DEVICE_V1);
    active=0;return true;
}
extern unsigned transfer_done(unsigned,unsigned,uint8_t *);
static void h_out16(uint16_t p,uint16_t v){
    assert(v==0&&p==0x1000+QUEUE_NOTIFY&&unit==&drives[0]&&active);
    assert(ctl.status==0xff&&ctl.header.type==BLK_IN&&!ctl.header.reserved);
    const struct descriptor *chain=(const void *)ctl.queue;
    const unsigned slot=unit->completed->index%unit->count;
    assert((uint16_t)(unit->completed->index+1)==unit->avail->index&&unit->avail->ring[slot]==0);
    assert(chain[0].address==0x3000000+offsetof(struct virtio_control,header)&&chain[0].length==16&&chain[0].flags==1&&chain[0].next==1);
    assert(chain[1].address==0x4000000&&chain[1].length==active&&chain[1].flags==3&&chain[1].next==2);
    assert(chain[2].address==0x3000000+offsetof(struct virtio_control,status)&&chain[2].length==1&&chain[2].flags==2);
    assert(ctl.header.sector+active/512<=131072);
    assert(pread(fd,scratch,active,ctl.header.sector*512)==(ssize_t)active);
    unsigned shortfall=transfer_done((unsigned)ctl.header.sector,active/512,scratch);
    ctl.status=0;unit->completed->ring[slot].id=0;unit->completed->ring[slot].length=active+1-shortfall;
    __atomic_store_n(&unit->completed->index,unit->avail->index,__ATOMIC_RELEASE);
}
void host_drive(const char *path){
    struct stat s;assert(lstat(path,&s)==0&&S_ISREG(s.st_mode));fd=open(path,O_RDONLY|O_NOFOLLOW);assert(fd>=0&&fstat(fd,&s)==0&&S_ISREG(s.st_mode)&&s.st_size==67108864);
    found=1;unit=&drives[0];
    *unit=(struct drive){.ports={unit,1},.dma={unit,1},.payload={scratch,sizeof scratch,2},
      .ring={.bus=0x3000000,.token=3},.shared=&ctl,.avail=(void *)(ctl.queue+4096),.completed=(void *)(ctl.queue+8192),
      .pci={.device=4,.class_code=1,.vendor_id=0x1af4,.device_id=0x1001},
      .kind=PROTECTED,.capacity=131072,.reported_sectors=131072,.features=BLK_F_RO,.bar=0x1001,
      .subsystem=0x00021af4,.revision=0x01000000,.identity=7,.count=128,.io=0x1000,
      .type=OS_INSTALL_DISK_VIRTIO,.state=OS_INSTALL_DISK_READONLY,.boot_config=true,.boot_ready=true};
    assert(!request(0,BLK_OUT,1)&&!request(0,BLK_FLUSH,0)&&token==0);
}
