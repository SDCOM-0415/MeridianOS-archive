from pathlib import Path
def clip(p,a,b):
    s=Path(p).read_text(); i=s.index(a); return s[i:s.index(b,i+len(a))]
print(r'''
#include <assert.h>
#include <stddef.h>
#include <stdio.h>
#include "block_geometry.h"
#include <os/ahci.h>
#include <os/module_services.h>
struct drive { struct os_pci_function pci; uint64_t identity,reported_sectors; uint8_t type,port,sata_index,state; bool boot_config,boot_ready,supports_flush; };
static struct drive drives[4],*transaction;
static bool editing,topology;
static unsigned found;
#if OS_AHCI
static struct os_ahci_disk_v1 sata[4];
static bool online=true;
bool os_ahci_cached_online_v1(unsigned i){ return !i&&online; }
uint16_t os_ahci_cached_word106_v1(unsigned i){ return i?0:0x4000; }
#endif
static bool media_read_only(const struct drive *d){ return d->state==OS_INSTALL_DISK_READONLY; }
struct upstream { uint16_t parent; uint8_t last,depth; };
static struct upstream buses[256];
static struct os_pci_function functions[2];
static struct os_pci_inventory_v1 inventory;
''')
print(clip('src/arch/x86_64/pci.c','struct os_pci_path_v1 os_pci_parent_v1','static void remember'))
print(clip('src/arch/x86_64/virtio_blk.c','#if OS_AHCI\n/* A controller may have stopped','#if OS_SHELL_INSTALLER\nstatic bool os_target_available'))
print(r'''
#if OS_DISK_INFO
struct storage_module_v1 {
    struct os_module_iface_v1 abi;
    void (*old)(void);
    enum os_block_geometry_status_v1 (*endpoint)(uint32_t,struct os_block_endpoint_v1 *);
};
static const struct storage_module_v1 storage={.abi={OS_MODULE_ABI_V1,sizeof(struct storage_module_v1)},.endpoint=os_disk_endpoint_v1};
static struct storage_module_v1 offered;
static int release;
int os_module_acquire_v1(uint32_t id,uint32_t abi,uint32_t size,struct os_module_ref_v1 *out){
    assert(id==OS_MOD_STORAGE && abi==OS_MODULE_ABI_V1);
    assert(size==offsetof(struct storage_module_v1,endpoint)+sizeof(storage.endpoint));
    if(offered.abi.version!=abi || offered.abi.size<size) return OS_MODULE_INVALID;
    *out=(struct os_module_ref_v1){.iface=&offered.abi,.token=1};
    return OS_MODULE_OK;
}
int os_module_release_v1(uint64_t token){ assert(token==1); return release; }
''')
print(clip('src/kernel/module_services.c','enum os_block_geometry_status_v1 os_storage_endpoint_v1','#endif\n\n#if OS_FAT32_DIR_DIAG'))
print(r'''
#endif
int main(void){
#if OS_DISK_INFO
    struct os_block_endpoint_v1 e;
    offered=storage; --offered.abi.size;
    assert(os_storage_endpoint_v1(1,&e)==OS_BLOCK_GEOMETRY_UNAVAILABLE&&!e.count);
    offered=storage; ++offered.abi.version;
    assert(os_storage_endpoint_v1(1,&e)==OS_BLOCK_GEOMETRY_UNAVAILABLE&&!e.count);
    offered=storage;
    assert(os_storage_endpoint_v1(1,&e)==OS_BLOCK_GEOMETRY_NO_SLOT&&!e.count);
    found=5;
    assert(os_storage_endpoint_v1(1,&e)==OS_BLOCK_GEOMETRY_INCOMPLETE&&!e.count);
    found=2;
    assert(os_disk_endpoint_v1(0,&e)==OS_BLOCK_GEOMETRY_INVALID&&!e.count);
    editing=true;
    assert(os_storage_endpoint_v1(1,&e)==OS_BLOCK_GEOMETRY_BUSY&&!e.count);
    editing=false;
    transaction=&drives[0];
    assert(os_storage_endpoint_v1(1,&e)==OS_BLOCK_GEOMETRY_BUSY&&!e.disk.ordinal);
    transaction=NULL;
    functions[0]=(struct os_pci_function){.bus=0,.device=3,.vendor_id=0x1234};
    functions[1]=(struct os_pci_function){.bus=3,.device=2,.vendor_id=0x1af4};
    inventory.count=2; topology=true; buses[3]=(struct upstream){1,3,1};
    drives[0]=(struct drive){.pci=functions[1],.identity=88,.reported_sectors=262144,.boot_config=true,.type=OS_INSTALL_DISK_VIRTIO};
    drives[1]=(struct drive){.pci=functions[0],.identity=99,.reported_sectors=524288,.type=OS_INSTALL_DISK_AHCI,.port=7,.state=OS_INSTALL_DISK_PROTECTED};
    assert(os_storage_endpoint_v1(1,&e)==0 && e.controller_path.kind==OS_PCI_BRIDGE_V1 && e.controller_path.parent.device==3 && e.disk.identity==88);
    topology=false;
    assert(os_storage_endpoint_v1(1,&e)==0&&!e.controller_path.kind);
    topology=true; drives[0].pci.vendor_id++;
    assert(os_storage_endpoint_v1(1,&e)==0&&!e.controller_path.kind);
    drives[0].reported_sectors=0;
    assert(os_storage_endpoint_v1(1,&e)==OS_BLOCK_GEOMETRY_UNSUPPORTED&&!e.geometry.source&&e.disk.ordinal==1);
#if OS_AHCI
    assert(os_storage_endpoint_v1(2,&e)==0&&e.disk.port==7&&e.controller_path.kind==OS_PCI_ROOT_V1);
    online=false;
    assert(os_storage_endpoint_v1(2,&e)==0&&e.disk.state==OS_INSTALL_DISK_ERROR&&e.disk.identity==99);
#endif
    assert(os_storage_endpoint_v1(3,&e)==OS_BLOCK_GEOMETRY_NO_SLOT&&e.count==2&&!e.disk.ordinal);
    offered.endpoint=NULL;
    assert(os_storage_endpoint_v1(1,&e)==OS_BLOCK_GEOMETRY_UNAVAILABLE&&!e.count);
    offered=storage; release=OS_MODULE_BUSY;
    assert(os_storage_endpoint_v1(1,&e)==OS_BLOCK_GEOMETRY_BUSY&&!e.count&&!e.disk.ordinal);
#else
    assert(os_disk_list_v1(NULL,0)==0);
    struct os_block_geometry_v1 g;
    assert(os_disk_geometry_v1(1,&g)==OS_BLOCK_GEOMETRY_NO_SLOT);
    assert(!os_pci_parent_v1(NULL).kind);
#endif
    puts("PASS host endpoint fixture");
}
''')
