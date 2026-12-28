/* Isolated host test of the real namespace inspection call order.
 * No actual storage, VFS table, executable, or permissions are constructed. */
#include <assert.h>
#include <stdio.h>
#include <string.h>
#include "src/boot/installed/main.c"

enum Mode {
    OK, NON_BSP, ACQUIRE_FAIL, NO_VIEW, WRONG_FILE, WRONG_DIR, WRONG_ABI,
    DIRECTORY_FAIL, FILE_FAIL, RELEASE_FAIL, LOST, CHANGED, FINAL_LOST,
    WITH_MOTD, PREEXISTING, TOTAL
};
static enum Mode mode;
static struct os_installed_expect_v1 fixture;
static struct os_vfs_module_v1 vfs;
static unsigned opens, acquires, releases, observations, bspf, logs, hash_calls;
static const char valid_config[]="version=1\nhostname=fixture\nlocale=en-US\n";
bool os_scheduler_service_context_v1(void) { ++bspf; return mode != NON_BSP; }
uint64_t os_installed_namespace_v1(const struct os_installed_expect_v1 *p) {
    assert(p==&fixture); ++observations;
    if (mode==NO_VIEW || (releases && mode==LOST)) return 0;
    return releases && mode==CHANGED ? 9 : 8;
}
#if OS_INSTALLED_DEFAULTS
uint64_t os_installed_defaults_view_v1(void) { return mode==FINAL_LOST ? 0 : 8; }
#endif
void os_log(const char *s) { assert(s); ++logs; }
void os_log_uint(uint64_t x) { (void)x; }
void os_log_char(char c) { (void)c; }
bool os_installed_sha256_v1(const uint8_t *data,uint32_t len,uint8_t out[32]) {
    assert(data && len==1 && data[0]=='x'); ++hash_calls;
    memset(out,0,32); return true;
}
int os_module_acquire_v1(uint32_t id,uint32_t abi,uint32_t min,struct os_module_ref_v1 *out) {
    assert(id==OS_MOD_VFS && abi==OS_MODULE_ABI_V1 && min==offsetof(struct os_vfs_module_v1,write_file_path));
    ++acquires;
    if(mode==ACQUIRE_FAIL) return -1;
    out->iface=&vfs.abi; out->token=41; return OS_MODULE_OK;
}
int os_module_release_v1(uint64_t token) {
    assert(token==41); ++releases; return mode==RELEASE_FAIL ? -1 : OS_MODULE_OK;
}
int32_t os_vfs_open_installed_dir_v1(uint64_t owner,const char *p,uint32_t n,struct os_vfs_dir_opened_v1 *out) {
    assert(owner==1 && releases==0 && observations==1);
    ++opens; assert(opens==1 || opens==2);
    assert(opens==1 ? n==1 && !memcmp(p,"/",1) : n==5 && !memcmp(p,"/home",5));
    if (mode==DIRECTORY_FAIL) return OS_VFS_IO;
    *out=(struct os_vfs_dir_opened_v1){.token=opens,.count=1,.backend=OS_VFS_EXT4_V1};
    return OS_VFS_OK;
}
static int32_t wrong_dir(uint64_t owner,const char *p,uint32_t n,struct os_vfs_dir_opened_v1 *out) {
    (void)owner;(void)p;(void)n;(void)out; assert(0); return -1;
}
static int32_t dir_read(uint64_t owner,uint64_t token,uint32_t index,struct os_vfs_dir_entry_v1 *out) {
    assert(owner==1 && token==opens && index<=1);
    *out=(struct os_vfs_dir_entry_v1){0};
    return index==0 ? OS_VFS_OK : OS_VFS_END;
}
static int32_t close_dir(uint64_t owner,uint64_t token) { assert(owner==1 && token==opens); return 0; }
int32_t os_vfs_open_installed_v1(uint64_t owner,uint32_t flag,const char *p,uint32_t n,struct os_vfs_opened_v1 *out) {
    assert(owner==1 && flag==OS_VFS_OPEN_READ_V1 && releases==0 && observations==1);
    ++opens;
    if(opens==3) {
        assert(n==sizeof "/etc/meridian/defaults.conf"-1 && !memcmp(p,"/etc/meridian/defaults.conf",n));
        if (mode==FILE_FAIL) return OS_VFS_IO;
        *out=(struct os_vfs_opened_v1){.token=3,.size=sizeof valid_config-1};
    } else {
        assert(opens==4 && n==sizeof "/etc/motd"-1 && !memcmp(p,"/etc/motd",n));
        if(mode!=WITH_MOTD) return OS_VFS_NOT_FOUND;
        *out=(struct os_vfs_opened_v1){.token=4,.size=1};
    }
    return OS_VFS_OK;
}
static int32_t wrong_file(uint64_t owner,uint32_t flag,const char *p,uint32_t n,struct os_vfs_opened_v1 *out) {
    (void)owner;(void)flag;(void)p;(void)n;(void)out; assert(0); return -1;
}
static int32_t fake_read(uint64_t o,uint64_t t,uint64_t offset,void *dst,uint32_t n,uint32_t *out) {
    assert(o==1 && t==opens && !offset && n==(t==3 ? sizeof valid_config-1 : 1));
    memcpy(dst,t==3 ? valid_config : "x",n); *out=n; return 0;
}
static int32_t fake_stat(uint64_t o,uint64_t t,struct os_vfs_snapshot_stat_v1 *out) {
    assert(o==1 && t==opens && (t==3 || t==4));
    *out=(struct os_vfs_snapshot_stat_v1){.size=(t==3 ? sizeof valid_config-1 : 1),
        .backend=OS_VFS_EXT4_V1,.supported=OS_VFS_STAT_UNIX_V1,.mode=(t==3 ? 0644 : 0444)};
    return 0;
}
static int32_t fake_close(uint64_t o,uint64_t t) { assert(o==1 && t==opens); return 0; }
int main(void) {
    unsigned count=0;
    for(uint64_t layout=1;layout<=2;++layout) for(mode=0;mode<TOTAL;mode=(enum Mode)(mode+1)){
        unsigned expected=mode==OK || mode==WITH_MOTD;
#if !OS_INSTALLED_DEFAULTS
        if(mode==PREEXISTING) continue;
        if(mode==FINAL_LOST) expected=1;
#endif
        ++count;
        opens=acquires=releases=observations=bspf=logs=hash_calls=0;
        fixture.layout=layout;
        vfs=(struct os_vfs_module_v1){
            .abi={.version=OS_MODULE_ABI_V1,.size=offsetof(struct os_vfs_module_v1,write_file_path)},
            .open_path=(mode==WRONG_FILE?wrong_file:os_vfs_open_installed_v1),
            .open_dir_path=(mode==WRONG_DIR?wrong_dir:os_vfs_open_installed_dir_v1),
            .read=fake_read,.stat_snapshot=fake_stat,.close=fake_close,.read_dir_entry=dir_read,.close_dir=close_dir
        };
        if(mode==WRONG_ABI) ++vfs.abi.size;
#if OS_INSTALLED_DEFAULTS
        installed=(struct os_installed_defaults_v1){0};
        if(mode==PREEXISTING) { installed.view=8; installed.hostname[0]='p'; }
#endif
        const bool ok=inspect_namespace(&fixture);
        assert(ok==expected && bspf);
        if(mode==NON_BSP || mode==ACQUIRE_FAIL || mode==PREEXISTING) {
            assert(acquires==(unsigned)(mode==ACQUIRE_FAIL) && !releases && !observations && !opens);
        } else {
            assert(acquires==1 && releases==1);
            unsigned expected_opens=4;
            if(mode>=NO_VIEW && mode<=WRONG_ABI) expected_opens=0;
            if(mode==DIRECTORY_FAIL) expected_opens=1;
            if(mode==FILE_FAIL) expected_opens=3;
            assert(opens==expected_opens);
            assert(observations==(unsigned)(1+(opens==4 && mode!=RELEASE_FAIL)));
        }
        assert(hash_calls==(unsigned)(mode==WITH_MOTD));
        assert((logs!=0)==ok);
#if OS_INSTALLED_DEFAULTS
        if(expected) { assert(installed.view==8 && !strcmp((char *)installed.hostname,"fixture")); }
        else if(mode==PREEXISTING) assert(installed.view==8 && installed.hostname[0]=='p');
        else {
            const struct os_installed_defaults_v1 zero={0}, current=os_boot_defaults_v1();
            assert(!memcmp(&zero,&installed,sizeof zero) && !memcmp(&zero,&current,sizeof zero));
        }
#endif
    }
    printf("PASS installed boot namespace checks defaults=%d cases=%u\n",OS_INSTALLED_DEFAULTS,count);
    return 0;
}
