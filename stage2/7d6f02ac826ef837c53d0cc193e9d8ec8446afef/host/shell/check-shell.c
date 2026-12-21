/* Archive-only isolated host fixture: no block I/O. */
#include <assert.h>
#include <stdio.h>
#include <string.h>
#include "src/kernel/shell.c"
static char transcript[16000];
static size_t used;
static unsigned runs;
static char model[40] = "TEST\033\nMODEL";
static struct os_install_disk_v1 rows[] = {
    {.identity=17,.sectors=262144,.ordinal=1,.state=OS_INSTALL_DISK_CANDIDATE,.type=OS_INSTALL_DISK_VIRTIO},
    {.identity=21,.sectors=20971520,.ordinal=2,.state=OS_INSTALL_DISK_CANDIDATE,.type=OS_INSTALL_DISK_AHCI,.port=5,.bus=0,.device=31,.function=2}
};
int os_chardev_write(const struct os_chardev *dev, const void *src, size_t n) {
    (void)dev; assert(used+n < sizeof transcript); memcpy(transcript+used,src,n);
    used+=n; transcript[used]=0; return n;
}
uint32_t os_disk_list_v1(struct os_install_disk_v1 *disks, uint32_t limit) {
    assert(limit>=2); memcpy(disks,rows,sizeof rows); return 2;
}
const char *os_disk_model_v1(const struct os_install_disk_v1 *disk) {
    assert(disk->type==OS_INSTALL_DISK_AHCI); return model;
}
static bool run(const struct os_install_disk_v1 *disk, bool uefi, unsigned lang,
                void (*progress)(void *, unsigned), void *ctx) {
    assert(disk->identity==21 && uefi && lang==OS_LANG_ZH_CN);
    ++runs; progress(ctx, 100); return true;
}
static struct os_installer_module_v1 installer = {.list=os_disk_list_v1,.run_localized=run};
static struct os_locale_module_v1 locale = {.id=os_locale_id_v1,.translate=os_tr_v1,.translate_for=os_tr_language_v1};
bool os_language_save_v1(unsigned id) { (void)id; return false; }
int os_module_acquire_v1(uint32_t id, uint32_t version, uint32_t min_size, struct os_module_ref_v1 *out) {
    assert(version==1); (void)min_size;
    assert(id==OS_MOD_INSTALLER || id==OS_MOD_LOCALE);
    out->iface=id==OS_MOD_INSTALLER ? &installer.abi : &locale.abi; out->token=1; return OS_MODULE_OK;
}
int os_module_release_v1(uint64_t token) { assert(token==1); return OS_MODULE_OK; }
int main(void) {
    struct os_shell sh = {0};
    assert(os_shell_list_disks_v1(&sh));
    assert(strstr(transcript,"1) vd0 - 128 MiB - Virtio block"));
    assert(strstr(transcript,"2) sd1 - 10240 MiB - SATA (AHCI) p5 TEST??MODEL [PCI 00:1f.2]"));
    assert(!strchr(transcript,27));
    puts("PASS: mixed inventory and sanitized model");
    memset(model,'q',sizeof model);
    for (int i=0;i<3;i++) {
        const char *answers[]={"ERASE vd1","ERASE sd0","ERASE sd1"};
        used=0;
        os_locale_command_v1("zh-CN"); assert(install_command(&sh,"install"));
        os_locale_command_v1("zh-TW"); assert(install_command(&sh,"2")); assert(install_command(&sh,"uefi"));
        assert(install_command(&sh,"yes"));
        assert(strstr(transcript,"启动区 62 MiB，DATA 62 MiB，其余容量不使用。"));
        assert(strstr(transcript,"输入 ERASE sd1 确认清空")); assert(install_command(&sh,answers[i]));
        assert(!sh.install_mode && runs==(unsigned)(i==2));
        if (i==2) assert(strstr(transcript,"安装完成。"));
    }
    puts("PASS: confirmation binds both disk type and ordinal; wizard preserves current language");
    rows[1].state=OS_INSTALL_DISK_READONLY;
    used=0;
    assert(install_command(&sh,"install")); assert(strstr(transcript,"唯讀"));
    assert(install_command(&sh,"2")); assert(!sh.install_mode && runs==1);
    assert(install_command(&sh,"install")); assert(install_command(&sh,"1"));
    assert(install_command(&sh,"legacy")); assert(install_command(&sh,"yes"));
    assert(strstr(transcript,"輸入 ERASE vd0 確認清空"));
    assert(install_command(&sh,"ERASE sd0")); assert(!sh.install_mode && runs==1);
    puts("PASS: read-only rejection, Virtio prompt and wrong-bus cancellation");
}
