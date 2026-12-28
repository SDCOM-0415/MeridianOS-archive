/* Host-only lifecycle checks for the unmodified deployment selector, view and VFS.
 * Synthetic inventory and synchronous read-only visitor. No device, account,
 * user process, program review, service registration, file read or media write. */
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/wait.h>
#include <unistd.h>
#include <os/installed_selection.h>
#include <os/vfs_read.h>

typedef struct os_installed_inventory_v1 Inventory;
typedef struct os_installed_expect_v1 Expected;
typedef struct os_installed_candidates_v1 Selected;
typedef struct os_vfs_opened_v1 File;
typedef struct os_vfs_dir_opened_v1 Directory;
extern int32_t os_vfs_open_installed_v1(uint64_t, uint32_t, const char *, uint32_t, File *);
extern int32_t os_vfs_open_installed_dir_v1(uint64_t, const char *, uint32_t, Directory *);
extern int32_t os_vfs_close_v1(uint64_t, uint64_t);
extern int32_t os_vfs_close_dir_v1(uint64_t, uint64_t);

/* Borrow the private installed_io.rs callback layout only while called. */
struct os_installed_request_v1 {
    uint32_t action, role;
    void *seal;
    const uint8_t *record, *path;
    uint32_t length;
    void *file, *meta, *dir, *programs;
};
_Static_assert(sizeof(struct os_installed_request_v1) == 72 &&
               offsetof(struct os_installed_request_v1, file) == 40, "visitor layout");
enum { ROOT_A = 1, ROOT_B, HOME };
enum { PREPARE = 1, CONFIRM, FILE_OPEN, DIR_OPEN };
enum Edge { STEADY, SELECT, PUBLISH, PREPARED, BEFORE_OPEN, PROVISIONAL, CONFIRMED };
enum Fault { NONE, ABSENT, PART_CHANGED, FS_CHANGED, NO_RO, EPOCH, NO_SCAN, NO_CONFIRM };
enum { OWNER = 1 };
static uint8_t record[256];
static Expected expected;
static Inventory inventory;
static enum Edge edge;
static enum Fault fault;
static unsigned layout, observed, requests, confirms;
static bool active;
static const struct Probe {
    const char *path, *at_home; /* NULL for a ROOT path in both layouts. */
    unsigned action;
    int rc;
} probes[] = {
    {"/etc/public", NULL, FILE_OPEN, 0},
    {"/home/public", "/public", FILE_OPEN, 0},
    {"/", NULL, DIR_OPEN, 0},
    {"/home", "/", DIR_OPEN, 0},
    {"/home/sub", "/sub", DIR_OPEN, 0},
    {"/home2", NULL, DIR_OPEN, 0},
    {"/home/missing", "/missing", FILE_OPEN, OS_VFS_NOT_FOUND},
};
static const struct Probe *probe;
static unsigned target(void) { return layout == 1 ? 0 : 1; }
static void trigger(enum Edge at) { if (at == edge) active = true; }
bool os_scheduler_service_context_v1(void) { return true; } /* synchronous host */
static void seed(void) {
    /* Public codec fixture only: not a PE, proof, manifest or boot grant. */
    memcpy(record, "MRDROOT\0\1\0\0\1\x64\x86\1", 15);
    record[15] = layout;
    record[16] = 3;
    memcpy(record+24, "dev", 3);
    record[72] = 1; record[80] = 2;
    record[112] = 3; record[120] = 4;
    record[152] = 0x90; record[153] = 6; record[160] = 5;
    expected.layout = layout;
    expected.manifest_bytes = 1680;
    expected.manifest_sha256[0] = 5;
    inventory.gpt.total = inventory.gpt.shown = layout;
    inventory.gpt.count = 1;
    inventory.gpt.transport[0] = 1;
    inventory.gpt.disk_ids[0][0] = 0x55;
    inventory.disks[0] = (struct os_installed_drive_v1){
        .identity=7, .sectors=262144, .device=3, .transport=1
    };
    for (unsigned i = 0; i < layout; ++i) {
        struct os_installed_volume_v1 *v = i ? &expected.home : &expected.root;
        memset(v->partuuid, i ? 0x33 : 0x11, 16);
        memset(v->fs_uuid, i ? 0x44 : 0x22, 16);
        memcpy(record+192+32*i, v->partuuid, 16);
        memcpy(record+208+32*i, v->fs_uuid, 16);
        struct os_partuuid_row_v1 *p = &inventory.gpt.rows[i];
        p->ordinal=1; p->number=i+1; p->first=2048+65536*i; p->sectors=65536;
        memcpy(p->id,v->partuuid,16);
        const uint8_t data[16] = {0x0f,0xc6,0x3d,0xaf,0x84,0x83,0x47,0x72,
                                  0x8e,0x79,0x3d,0x69,0xd8,0x47,0x7d,0xe4};
        memcpy(p->type,data,16);
    }
}
static bool scan(Inventory *out) {
    ++observed;
    *out = inventory;
    if (active) {
        if (fault == NO_SCAN) return false;
        if (fault == EPOCH) ++out->disks[0].epoch;
        if (fault == PART_CHANGED) out->gpt.rows[target()].id[0]++;
        if (fault == ABSENT) {
            out->gpt.total = out->gpt.shown = target();
            memset(&out->gpt.rows[target()],0,sizeof out->gpt.rows[0]);
        }
    }
    return true;
}
static unsigned index_of(const char *key, uint32_t n) {
    assert(n == 36);
    if (!memcmp(key,"11111111-1111-1111-1111-111111111111",36)) return 0;
    assert(layout == 2 && !memcmp(key,"33333333-3333-3333-3333-333333333333",36));
    return 1;
}
static enum os_partuuid_status_v1 inspect(const char *key, uint32_t n,
    enum os_ext4_status_v1 *status, struct os_ext4_report_v1 *out) {
    const unsigned i = index_of(key,n);
    *out = (struct os_ext4_report_v1){.blocks=8192,.mode=0755};
    memcpy(out->uuid,i ? expected.home.fs_uuid : expected.root.fs_uuid,16);
    if (active && i == target() && fault == FS_CHANGED) ++out->uuid[0];
    *status = OS_EXT4_OK;
    return OS_PARTUUID_OK;
}
static bool read_only(const struct os_installed_location_v1 *loc) {
    return !(active && fault == NO_RO && loc->partition.number == target()+1);
}
static int32_t visit(const char *key, uint32_t n, const struct os_installed_request_v1 *q) {
    unsigned i = index_of(key,n);
    assert(q->role == (i ? HOME : layout) && q->seal && !q->programs);
    assert(!memcmp(q->record,record,sizeof record));
    if (q->action == PREPARE || q->action == CONFIRM) {
        assert(!q->path && !q->length && !q->file && !q->meta && !q->dir);
        if (q->action == CONFIRM) ++confirms;
        if (i == target()) {
            if (q->action == CONFIRM && active && fault == NO_CONFIRM) return OS_VFS_IO;
            trigger(q->action == PREPARE ? PREPARED : CONFIRMED);
        }
        return 0;
    }
    assert(probe && q->action == probe->action);
    const bool home = layout == 2 && probe->at_home != NULL;
    const char *local = home ? probe->at_home : probe->path;
    assert(i == (unsigned)home && strlen(local) == q->length && !memcmp(q->path,local,q->length));
    ++requests;
    if (q->action == DIR_OPEN) {
        assert(!q->file && !q->meta && q->dir);
        const uint32_t empty = 0;
        memcpy(q->dir,&empty,4);
    } else {
        assert(q->file && q->meta && !q->dir);
        if (!probe->rc) {
            const uint32_t length=1, meta[4]={OS_VFS_STAT_UNIX_V1,0,0,0644};
            memcpy(q->file,&length,4);
            memcpy((unsigned char *)q->file+4,"x",1);
            memcpy(q->meta,meta,sizeof meta);
        }
    }
    trigger(PROVISIONAL);
    return probe->rc;
}
static uint64_t capture(unsigned which, int wanted) {
    probe = &probes[which];
    const uint32_t n = strlen(probe->path);
    if (probe->action == DIR_OPEN) {
        Directory d = {123,456,789};
        assert(os_vfs_open_installed_dir_v1(OWNER,probe->path,n,&d) == wanted);
        if (wanted) assert(!d.token && !d.count && !d.backend);
        else assert(d.token && !d.count && d.backend == OS_VFS_EXT4_V1);
        return d.token;
    }
    File f = {123,456,789};
    assert(os_vfs_open_installed_v1(OWNER,OS_VFS_OPEN_READ_V1,probe->path,n,&f) == wanted);
    if (wanted) assert(!f.token && !f.size && !f.reserved);
    else assert(f.token && f.size == 1 && !f.reserved);
    return f.token;
}
static void one(unsigned mode, enum Edge phase, enum Fault problem, unsigned which) {
    layout = mode; fault = problem;
    seed();
    assert(!os_installed_defaults_view_v1());
    Selected s, zero = {0};
    memset(&s,0xa5,sizeof s);
    if (phase == SELECT) active = true;
    const char *err = os_installed_select_v1(&expected,scan,inspect,&s);
    if (phase == SELECT) {
        assert(err && !memcmp(&s,&zero,sizeof s) && !requests && !confirms);
        assert(!os_installed_defaults_view_v1());
        return;
    }
    assert(!err && observed == 2 && s.root.disk.identity && (!!s.home.disk.identity == (mode == 2)));
    edge = phase == PREPARED ? PREPARED : STEADY;
    if (phase == PUBLISH) active = true;
    err = os_installed_publish_v1(record,&s,scan,inspect,read_only,visit);
    const uint64_t view = os_installed_defaults_view_v1();
    if (phase == PUBLISH || phase == PREPARED) {
        assert(active && err && !view && !requests);
        if (phase == PREPARED) assert(confirms == mode);
        return;
    }
    assert(!err && view && confirms == mode);
    uint64_t token[4]; /* public ROOT/HOME files + directories, no content reads */
    for (unsigned k = 0; k < 4; ++k) {
        token[k] = capture(k,0);
        if (k) assert(token[k] > token[k-1]);
        assert(os_installed_defaults_view_v1() == view);
    }
    assert(requests == 4 && confirms == 5*mode);
    edge = phase;
    trigger(BEFORE_OPEN);
    uint64_t extra = capture(which,phase == STEADY ? probes[which].rc : OS_VFS_IO);
    assert(requests == (phase == BEFORE_OPEN ? 4u : 5u));
    assert(confirms == (phase == BEFORE_OPEN ? 5u : 6u)*mode);
    if (phase == STEADY) {
        assert(!active && os_installed_defaults_view_v1() == view);
        if (extra) assert((probes[which].action == DIR_OPEN ?
            os_vfs_close_dir_v1(OWNER,extra) : os_vfs_close_v1(OWNER,extra)) == 0);
    } else {
        assert(active && !extra && !os_installed_defaults_view_v1());
    }
    const int close_rc = phase == STEADY ? OS_VFS_OK : OS_VFS_STALE;
    for (unsigned k = 0; k < 4; ++k) {
        assert((k<2 ? os_vfs_close_v1(OWNER,token[k]) :
                       os_vfs_close_dir_v1(OWNER,token[k])) == close_rc);
    }
    const unsigned old_observed = observed;
    os_installed_stop_v1(); os_installed_stop_v1();
    assert(!os_installed_defaults_view_v1() && observed == old_observed);
}
static unsigned counts[7];
static void run(unsigned mode, enum Edge phase, enum Fault problem, unsigned which) {
    pid_t child = fork();
    assert(child >= 0);
    if (!child) { one(mode,phase,problem,which); _exit(0); }
    int status;
    assert(waitpid(child,&status,0) == child);
    if (!WIFEXITED(status) || WEXITSTATUS(status)) {
        fprintf(stderr,"failed layout=%u edge=%u fault=%u path=%u status=%d\n",
                mode,phase,problem,which,status);
        exit(1);
    }
    counts[phase]++;
}
int main(void) {
    for (unsigned mode = 1; mode <= 2; mode++) {
        memset(counts,0,sizeof counts);
        for (unsigned f = ABSENT; f <= NO_CONFIRM; ++f) {
            if (f <= FS_CHANGED || f == NO_SCAN) run(mode,SELECT,f,0);
            if (f != NO_CONFIRM) run(mode,PUBLISH,f,0);
            run(mode,PREPARED,f,0);
        }
        for (unsigned i = 0; i < sizeof probes/sizeof *probes; ++i) {
            run(mode,STEADY,NONE,i);
            for (unsigned f = ABSENT; f <= NO_CONFIRM; ++f) {
                if (f != NO_CONFIRM) run(mode,BEFORE_OPEN,f,i);
                run(mode,PROVISIONAL,f,i);
                if (f != NO_CONFIRM) run(mode,CONFIRMED,f,i);
            }
        }
        printf("layout=%c stable=%u select=%u publish=%u prepared=%u before_open=%u provisional=%u confirmed=%u\n",
               mode == 1 ? 'A':'B', counts[STEADY],counts[SELECT],counts[PUBLISH],
               counts[PREPARED],counts[BEFORE_OPEN],counts[PROVISIONAL],counts[CONFIRMED]);
    }
}
