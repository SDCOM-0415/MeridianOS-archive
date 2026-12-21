/* Archive fixture: fake storage, no file or disk is touched. */
#include <os/install_io.h>
#include <os/locale.h>
#include <assert.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>

const uint8_t os_install_pe[1024] = {'M','Z'};
const uint32_t os_install_pe_size = sizeof os_install_pe;
const uint8_t os_install_mbr[512] = {0xfa};
const uint8_t os_install_stage2[32*512] = {0x66};

static const struct os_install_disk_v1 disk = {.sectors=OS_INSTALL_DATA_SECTORS,
    .identity=17, .ordinal=2, .state=OS_INSTALL_DISK_CANDIDATE, .type=OS_INSTALL_DISK_VIRTIO};
static unsigned writes, progress_at, expected, localized, original, cancelled, started;
static bool begun, reject_begin, reject_write, reject_commit;

static uint64_t stamp(void) { return 123; }
static bool available(void) { return !begun; }
static bool begin(void) {
    ++started;
    assert(!begun);
    begun = !reject_begin;
    return begun;
}
static bool begin_selected(const struct os_install_disk_v1 *d) {
    assert(d == &disk);
    return begin();
}
static uint32_t sectors(void) { return OS_INSTALL_DATA_SECTORS; }
static uint32_t list(struct os_install_disk_v1 *out, uint32_t limit) {
    assert(limit == 1);
    out[0] = disk;
    return 1;
}
static bool write_target(uint32_t lba, const uint8_t data[512]) {
    assert(begun && progress_at < 95 && lba != 0 && lba != 34 && lba != 35 && data);
    ++writes;
    return !reject_write;
}
static void assert_commit(const uint8_t mbr[512]) {
    assert(begun && writes > 0 && progress_at == 95 && mbr[510] == 0x55 && mbr[511] == 0xaa);
}
static bool commit(const uint8_t mbr[512]) {
    assert_commit(mbr);
    assert(!expected && !localized);
    ++original;
    begun = false;
    return true;
}
static bool commit_localized(const uint8_t mbr[512], unsigned language) {
    assert_commit(mbr);
    assert(language == expected && !original);
    ++localized;
    if (reject_commit) return false;
    begun = false;
    return true;
}
static void cancel(void) {
    assert(begun);
    ++cancelled;
    begun = false;
}
static void progress(void *ctx, unsigned percent) {
    assert(ctx == &disk && (percent == 0 || percent > progress_at));
    progress_at = percent;
    /* Simulate other terminal's mutable preference mid-run. */
    if (percent == 30) (void)os_locale_command_v1("zh-TW");
}
static void reset(void) {
    assert(!begun);
    writes = progress_at = expected = localized = original = cancelled = started = 0;
    reject_begin = reject_write = reject_commit = false;
}
static const struct os_install_io_v1 full = {
    .abi = OS_INSTALL_IO_ABI, .size = sizeof full, .stamp = stamp,
    .available = available, .begin = begin, .write = write_target, .commit = commit,
    .cancel = cancel, .sectors = sectors, .list = list, .begin_selected = begin_selected,
    .commit_localized = commit_localized
};

int main(void) {
    os_locale_init_v1();
    assert(os_locale_id_v1() == OS_LANG_EN);
    (void)os_locale_command_v1("zh-CN");
    const unsigned snapshot = os_locale_id_v1();
    (void)os_locale_command_v1("zh-TW");
    const char *msg = "Installation cancelled.\n";
    assert(!strcmp(os_tr_language_v1(snapshot,msg),"已取消安装。\n"));
    assert(!strcmp(os_tr_language_v1(37,msg),msg));
    assert(!strcmp(os_tr_v1(msg),"已取消安裝。\n"));
    assert(os_locale_id_v1() == OS_LANG_ZH_TW);
    puts("Locale snapshot translates independently of mutable locale, valid/invalid IDs PASS");

    assert(os_install_bind_v1(&full));
    for (unsigned language=OS_LANG_EN; language<=OS_LANG_ZH_TW; ++language) {
        reset(); expected=language;
        assert(os_install_run_localized_v1(&disk,language&1,language,progress,(void*)&disk));
        assert(localized==1 && !original && !cancelled && progress_at==100 && started==1);
    }
    reset(); expected=snapshot;
    assert(os_install_run_localized_v1(NULL,false,snapshot,progress,(void*)&disk));
    assert(localized==1 && !original && progress_at==100);
    puts("Exact snapshot ID propagated for all three languages, normal and automation PASS");

    reset(); expected=snapshot; reject_begin=true;
    assert(!os_install_run_localized_v1(&disk,true,snapshot,progress,(void*)&disk));
    assert(started==1 && !writes && !localized && !cancelled);
    reset(); expected=snapshot; reject_write=true;
    assert(!os_install_run_localized_v1(&disk,false,snapshot,progress,(void*)&disk));
    assert(!localized && cancelled==1 && progress_at<95);
    reset(); expected=snapshot; reject_commit=true;
    assert(!os_install_run_localized_v1(&disk,true,snapshot,progress,(void*)&disk));
    assert(localized==1 && !original && cancelled==1 && progress_at==95);
    reset();
    assert(!os_install_run_localized_v1(&disk,true,0,progress,(void*)&disk));
    assert(!os_install_run_localized_v1(&disk,true,4,progress,(void*)&disk));
    assert(!started && !localized && !writes);
    puts("Denied preflight/write/commit and invalid locale do not report success PASS");

    struct os_install_io_v1 old=full;
    old.size=offsetof(struct os_install_io_v1,commit_localized);
    old.commit_localized=NULL;
    assert(os_install_bind_v1(&old));
    struct os_install_disk_v1 out;
    assert(os_install_list_v1(&out,1)==1 && out.identity==disk.identity);
    reset();
    assert(!os_install_run_localized_v1(&disk,true,snapshot,progress,(void*)&disk));
    assert(!started && !localized && !writes && !progress_at);
    assert(os_install_run_selected_v1(&disk,false,progress,(void*)&disk));
    assert(original==1 && localized==0 && progress_at==100);
    reset();
    assert(os_install_run_v1(true,progress,(void*)&disk));
    assert(original==1 && localized==0 && progress_at==100);
    puts("Previous ABI prefix, enumeration, and original commits remain compatible PASS");
}
