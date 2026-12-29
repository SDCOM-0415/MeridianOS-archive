/* Host-only RAM-backed Virtio. Exercise the actual driver's PCI checks,
 * request path and completion validation. Never execute privileged I/O. */
#include <assert.h>
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <fcntl.h>
#include <sys/mman.h>
#include <sys/stat.h>
#include <unistd.h>
#include <os/arch.h>
static uint8_t hin8(uint16_t);
static uint32_t hin32(uint16_t);
static void hout8(uint16_t,uint8_t);
static void hout16(uint16_t,uint16_t);
static void hout32(uint16_t,uint32_t);
#define os_in8 hin8
#define os_in32 hin32
#define os_out8 hout8
#define os_out16 hout16
#define os_out32 hout32
#include "src/arch/x86_64/virtio_blk.c"
static struct virtio_control ctrl;
static uint8_t payload[64*512];
static const uint8_t *image;
static uint32_t image_size, mapped;
static unsigned commands, nsectors, n64, gpt, maps, unmaps, fault, strikes, post_swap;
static unsigned seq[65536], saved[65536], saved_len;
static unsigned bad_at;
enum { SHORT=1, STATUS_BAD, PAGE_DIFF, SWAP, BAD_DMA, GPT_DIFF, PAGE_TAIL, LAST_GPT };
static void reset(unsigned code) {
    memset(&ctrl,0,sizeof ctrl);
    memset(drives,0,sizeof drives); found=1; unit=drives;
    unit->pci=(struct os_pci_function){.vendor_id=0x1af4,.device_id=0x1001,.class_code=1,.device=4};
    unit->bar=0xc001; unit->io=0xc000; unit->revision=0x01000000;
    unit->ports.owner=unit; unit->ports.token=1;
    unit->count=8; unit->identity=0x10; unit->epoch=7;
    unit->type=OS_INSTALL_DISK_VIRTIO; unit->kind=PROTECTED;
    unit->capacity=unit->reported_sectors=image_size; unit->features=BLK_F_RO;
    unit->boot_config=unit->boot_ready=true; unit->state=OS_INSTALL_DISK_READONLY;
    unit->shared=&ctrl; unit->ring.bus=0x300000;
    unit->avail=(void*)(ctrl.queue+unit->count*sizeof(struct descriptor));
    unit->completed=(void*)(ctrl.queue+4096);
    unit->payload=(struct os_dma_buffer_v1){payload,sizeof payload,12};
    commands=nsectors=n64=gpt=mapped=maps=unmaps=strikes=post_swap=0; fault=code;
}
static uint8_t hin8(uint16_t port) {assert(port==unit->io+STATUS);return READY;}
static void hout8(uint16_t port,uint8_t v) {assert(port==unit->io+STATUS && !v);}
static void hout32(uint16_t port,uint32_t v) {(void)port;(void)v;abort();}
static uint32_t hin32(uint16_t port) {
    switch(port-unit->io) {
    case HOST_FEATURES:return unit->features ^ (post_swap?BLK_F_RO:0);
    case CAPACITY:return image_size;
    case CAPACITY+4:return 0;
    case QUEUE_PFN:return unit->ring.bus>>12;
    default:abort();
    }
}
uint32_t os_pci_read32(const struct os_pci_function *f,uint8_t reg) {
    assert(f==&unit->pci);
    switch(reg) {
    case 0:return ((uint32_t)f->device_id<<16)|f->vendor_id;
    case 4:return PCI_IO|PCI_MASTER;
    case 8:return unit->revision;
    case 12:return 0;
    case 16:return unit->bar;
    case 44:return unit->subsystem;
    default:abort();
    }
}
void os_pci_set_command(const struct os_pci_function*f,uint16_t val){assert(f==&unit->pci);assert(!(val&PCI_MASTER));}
const struct os_pci_inventory_v1 *os_pci_inventory_init_v1(void) {
    static const struct os_pci_inventory_v1 result={.cached=true,.count=1};return &result;
}
const struct os_iommu_info_v1 *os_iommu_query_v1(void) {
    static const struct os_iommu_info_v1 result={.direct=true};return &result;
}
struct os_pci_path_v1 os_pci_parent_v1(const struct os_pci_function *f){
    assert(f==&unit->pci);return (struct os_pci_path_v1){.kind=OS_PCI_ROOT_V1};
}
size_t os_pci_walk(os_pci_visit fn,void *ctx) {fn(&unit->pci,ctx);return 1;}
bool os_scheduler_service_context_v1(void){return true;}
uint64_t os_ticks(void){return 4;}
void os_log(const char*s){(void)s;}
struct os_dma_mapping_v1 os_dma_map_v1(struct os_dma_device_v1 d,struct os_dma_buffer_v1 buf,
                                      size_t off,size_t len,uint32_t direction){
    (void)d;assert(off==0&&buf.cpu==payload&&len&&len<=sizeof payload&&direction==OS_DMA_FROM_DEVICE_V1&&!mapped);
    maps++;mapped=(unsigned)len;return (struct os_dma_mapping_v1){0x500000,maps,len,direction,0};
}
bool os_dma_unmap_v1(struct os_dma_device_v1 d,struct os_dma_buffer_v1 b,struct os_dma_mapping_v1 m){
    (void)d;assert(b.cpu==payload && mapped==m.bytes&&m.token==maps&&maps==++unmaps);mapped=0;
    return !(fault==BAD_DMA&&strikes);
}
static void hout16(uint16_t port,uint16_t value) {
    assert(port==unit->io+QUEUE_NOTIFY && !value);
    struct descriptor *desc=(void*)ctrl.queue;
    const uint64_t lba=ctrl.header.sector;
    const unsigned n=desc[1].length/512;
    assert(ctrl.header.type==BLK_IN && !ctrl.header.reserved && desc[1].address==0x500000);
    assert(desc[1].flags==(DESC_NEXT|DESC_WRITE)&&n&&n<=64&&n*512==mapped);
    assert(lba+n<=image_size&&nsectors+n<sizeof seq/sizeof *seq);
    memcpy(payload,image+lba*512,mapped);
    ++commands; for(unsigned i=0;i<n;i++)seq[nsectors++]=lba+i;
    if(lba==0)++gpt;
    const int target=(n==64 && ++n64==1);
    const int tail=(n==56 && lba==2048+8*256);
    if((target && fault>=SHORT&&fault<=BAD_DMA) ||
       (tail && fault==PAGE_TAIL) || (fault==GPT_DIFF && n64 && lba==1) ||
       (fault==LAST_GPT && commands==bad_at)) {
        assert(!strikes++); if(fault==SWAP)post_swap=1;
        if(fault==PAGE_DIFF)payload[bad_at*4096+3200]^=1;
        if(fault==PAGE_TAIL)payload[mapped-1]^=1;
        if(fault==GPT_DIFF||fault==LAST_GPT)payload[20]^=1;
    }
    const unsigned slot=(uint16_t)(unit->avail->index-1)%unit->count;
    ctrl.status=(target&&fault==STATUS_BAD)?1:0;
    unit->completed->ring[slot].id=0;
    unit->completed->ring[slot].length=mapped+1-(target&&fault==SHORT);
    __atomic_store_n(&unit->completed->index,unit->avail->index,__ATOMIC_RELEASE);
}
void fixture_open(const char *name){
    int fd=open(name,O_RDONLY); assert(fd>=0);struct stat st;assert(fstat(fd,&st)==0&&S_ISREG(st.st_mode));
    image_size=st.st_size/512; image=mmap(NULL,st.st_size,PROT_READ,MAP_PRIVATE,fd,0);
    assert(image!=MAP_FAILED);close(fd);reset(0);
}
void fixture_begin(unsigned code,unsigned pos){reset(code);bad_at=pos;}
unsigned fixture_finish(unsigned mode,unsigned expected_gpt) {
    assert(!strikes);assert(maps==commands&&maps==unmaps&&!mapped&&gpt==expected_gpt);
    if(!saved_len){saved_len=nsectors;memcpy(saved,seq,nsectors*sizeof *seq);
      FILE *f=fopen(getenv("TRACE_FILE"),"wb");assert(f);
      assert(fwrite(seq,sizeof(unsigned),nsectors,f)==nsectors&&fclose(f)==0);
    }
    else assert(saved_len==nsectors && !memcmp(saved,seq,nsectors*sizeof *seq));
    printf("%s: commands=%u sectors=%u full64=%u GPT_scans=%u writes=0 flushes=0\n",
           !mode?"single":mode==1?"batch":mode==2?"missing":"repeat",commands,nsectors,n64,gpt);
    fflush(stdout);return commands;
}
void fixture_failed(void) {
    assert(strikes==1);
    if(fault>=SHORT&&fault<=BAD_DMA) assert(n64==1);
    if(fault==SHORT||fault==STATUS_BAD||fault==BAD_DMA) assert(unit->failure!=NULL);
}
void fixture_bounds(void){
    reset(0);
    struct os_partuuid_row_v1 p={.first=2048,.sectors=131072,.ordinal=1};
    struct partition_set s={.count=1,.slot={&p}};
    uint32_t len;
    #define BAD(i,n) do{len=1;assert(!read_partition_run(&s,(i),(n),&len)&&!len&&!commands);}while(0)
    BAD(0,0);BAD(0,9);BAD(16384,1);BAD(16377,8);BAD(UINT32_MAX,1);BAD(1,UINT32_MAX);
    p.first=UINT64_MAX;BAD(1,1);p.first=2048;
    p.sectors=UINT64_MAX;BAD(1,1);p.sectors=131072;
    p.ordinal=2;BAD(1,1);p.ordinal=1;
    s.count=0;BAD(1,1);s.count=17;BAD(1,1);s.count=1;
    found=2;BAD(1,1);found=1;
    unit->features=0;BAD(1,1);unit->features=BLK_F_RO;
    unit->type=OS_INSTALL_DISK_AHCI;BAD(1,1);unit->type=OS_INSTALL_DISK_VIRTIO;
    unit->type=OS_INSTALL_DISK_VIRTIO_MODERN;BAD(1,1);unit->type=OS_INSTALL_DISK_VIRTIO;
    post_swap=1;BAD(1,1);post_swap=0;
    assert(!read_partition_run(&s,0,1,NULL)&&!commands);
    assert(read_partition_run(&s,16376,8,&len)&&len==32768&&commands==1&&nsectors==64);
    assert(seq[0]==2048+8*16376&&seq[63]==2048+131072-1);
    assert(read_partition_run(&s,16383,1,&len)&&len==4096&&commands==2&&nsectors==72);
    puts("range: 17 invalid rejected before notify; exact last 8 and 1 accepted");
}
