// Host protocol test only. No guest program execution, real disk, login or deployment.
#include "service.h"
#include <meridian/start_pack.h>
#include <assert.h>
#include <stdio.h>
#include <string.h>
#include <stdint.h>

typedef struct meridian_native_reply_v1 R;
typedef struct mrd_storage_binding_v1 B;
typedef struct mrd_storage_observation_v1 S;
typedef struct meridian_native_entry_v1 E;
enum { BIND, READ1, READ2, AFTER1, AFTER2, STOP };
enum { TIMEOUT = MERIDIAN_NATIVE_TIMEOUT_V1, CANCEL = MERIDIAN_NATIVE_CANCELLED_V1,
       IO = MERIDIAN_NATIVE_IO_V1, CLOSED = MERIDIAN_NATIVE_CLOSED_V1 };
static struct {
    unsigned mode, layout, reads, ready, waits, writes, loops, stop_read;
    uint64_t now, deadline;
    R injected;
    char text[256];
} q;

static B binding(void) {
    B b = { .reader=1, .error=7, .ready_send=8, .stop_recv=9, .view=5, .inventory=6,
            .disk=10, .role=mrd_storage_role_v1, .layout=q.layout };
    if (b.role == MRD_STORAGE_MOUNT) {
        b.expected.mounts.root = (struct mrd_storage_mount_v1){
            .view=5,.generation=11,.partuuid={1},.fs_uuid={2}};
        if (q.layout==2)
            b.expected.mounts.home = (struct mrd_storage_mount_v1){
                .view=5,.generation=12,.partuuid={3},.fs_uuid={4}};
    } else {
        b.expected.device = (struct mrd_storage_disk_v1){ .sectors=131072,
                                                          .slots={1,2} };
    }
    return b;
}

static S sample(void) {
    B b=binding();
    S s={.version=1,.bytes=mrd_storage_bytes_v1,.role=mrd_storage_role_v1,.layout=q.layout,
         .sequence=q.reads,.tick=q.now,.view=b.view,.inventory=b.inventory,.disk=b.disk};
    if (b.role==MRD_STORAGE_MOUNT) {
        s.body.mount=(struct mrd_mount_observation_v1){
            .mounts=b.expected.mounts,.root_route=11,.home_route=q.layout==2?12:11,
            .admin_route=11,.roots=1,.volumes=q.layout,.read_only=q.layout,.confirmed=q.layout};
    } else {
        s.body.device=(struct mrd_device_observation_v1){
            .disk=b.expected.device,.reported_units=131072,.capacity_bytes=67108864,
            .disks=1,.total=2,.shown=2,.request_unit=512,.transport=1,.geometry_source=1,
            .read_only=1,.confirmed=q.layout};
    }
    return s;
}

R mrd_storage_call_v1(const struct meridian_native_call_v1 *c) {
    assert(++q.loops<64);
    assert((c->selector>>32)==(MERIDIAN_NATIVE_TAG_V1>>32));
    void *dst=(void *)(uintptr_t)c->b;
    switch ((uint32_t)c->selector) {
    case MERIDIAN_NATIVE_INFO_V1: return (R){0,15u|(1u<<7)|(1u<<8)|(1u<<9)|(1u<<10)};
    case MERIDIAN_NATIVE_PID_V1: return (R){0,2};
    case MERIDIAN_NATIVE_TICKS_V1: return (R){0,q.now};
    case MERIDIAN_NATIVE_READ_V1:
        assert(c->a==1 && c->d==q.now+100);
        q.deadline=c->d;
        if (c->c==sizeof(B)) {
            assert(!q.reads && !q.ready);
            if (q.mode==BIND) return q.injected;
            B b=binding();
            memcpy(dst,&b,sizeof b);
            return (R){0,sizeof b};
        }
        assert(c->c==mrd_storage_bytes_v1 && ++q.reads<=2);
        if (q.reads==q.mode && (q.mode==READ1 || q.mode==READ2)) {
            if (q.injected.status==TIMEOUT) q.now=q.deadline;
            if (q.injected.status==CLOSED && !q.injected.value) q.stop_read=1;
            return q.injected;
        }
        S s=sample();
        memcpy(dst,&s,c->c);
        if ((q.mode==AFTER1 && q.reads==1) || (q.mode==AFTER2 && q.reads==2))
            q.now=q.deadline;
        return (R){0,c->c};
    case MERIDIAN_NATIVE_RECV_V1:
        assert(c->a==9 && c->c==64);
        if (q.stop_read || (q.mode==STOP && c->d)) {
            memcpy(dst,"stop-v1",7);
            return (R){0,7};
        }
        if (!c->d) return (R){MERIDIAN_NATIVE_AGAIN_V1,0};
        assert(q.ready==1 && q.waits++==0 && c->d==q.now+100);
        q.now=c->d;
        return (R){TIMEOUT,0};
    case MERIDIAN_NATIVE_SEND_V1:
        assert(q.reads==1 && c->a==8 && !c->d && c->c==8 && !memcmp(dst,"ready-v1",8));
        assert(++q.ready==1);
        return (R){0,8};
    case MERIDIAN_NATIVE_WRITE_V1:
        assert(c->a==7 && !c->d && c->c && c->c<sizeof q.text-strlen(q.text));
        memcpy(q.text+strlen(q.text),dst,c->c);
        ++q.writes;
        return (R){0,c->c};
    default: assert(0);
    }
}

int main(void) {
    const struct meridian_start_field_v1 program = {
        (const uint8_t *)mrd_storage_program_v1,strlen(mrd_storage_program_v1)};
    _Alignas(16) struct { E entry; uint8_t args[32]; } x={0};
    struct meridian_start_pack_result_v1 p=meridian_start_pack_v1(x.args,sizeof x.args,&program,1,NULL,0);
    assert(!p.status);
    x.entry=(E){MERIDIAN_NATIVE_TAG_V1,sizeof(E)+p.size,100,2,{0,0,7,8,9}};
    const unsigned bad=mrd_storage_bytes_v1-1;
    const struct { unsigned mode,status,value,want; } cases[]={
        {BIND,TIMEOUT,0,MRD_STORAGE_CLOCK},{BIND,TIMEOUT,1,MRD_STORAGE_PROVIDER},
        {BIND,CANCEL,0,MRD_STORAGE_CANCELLED},{BIND,IO,0,MRD_STORAGE_PROVIDER},
        {READ1,TIMEOUT,0,MRD_STORAGE_CLOCK},{READ2,TIMEOUT,0,MRD_STORAGE_CLOCK},
        {READ1,TIMEOUT,1,MRD_STORAGE_IO},{READ2,TIMEOUT,1,MRD_STORAGE_IO},
        {READ1,CANCEL,0,MRD_STORAGE_CANCELLED},{READ2,CANCEL,0,MRD_STORAGE_CANCELLED},
        {READ1,IO,0,MRD_STORAGE_IO},{READ2,IO,0,MRD_STORAGE_IO},
        {READ1,0,bad,MRD_STORAGE_IO},{READ2,0,bad,MRD_STORAGE_IO},
        {READ1,CLOSED,0,MRD_STORAGE_IO},{READ2,CLOSED,0,MRD_STORAGE_STOPPED},
        {AFTER1,0,0,MRD_STORAGE_CLOCK},{AFTER2,0,0,MRD_STORAGE_CLOCK},
        {STOP,0,0,MRD_STORAGE_STOPPED},
    };
    unsigned errors=0, runs=0;
    for (unsigned layout=1;layout<=2;layout++) for (size_t i=0;i<sizeof cases/sizeof *cases;i++) {
        memset(&q,0,sizeof q);
        q.mode=cases[i].mode; q.layout=layout; q.now=5;
        q.injected=(R){cases[i].status,cases[i].value};
        uint32_t got=mrd_storage_entry_v1(&x.entry,x.entry.bytes);
        ++runs;
        if (got!=cases[i].want) {
            printf("%s layout=%u mode=%u reply=%llu:%llu got=%u want=%u\n",mrd_storage_program_v1,
                layout,q.mode,(unsigned long long)q.injected.status,(unsigned long long)q.injected.value,
                got,cases[i].want);
            ++errors;
        }
        unsigned second=(q.mode==READ2||q.mode==AFTER2);
        assert(q.reads==(q.mode==BIND?0:second?2:1));
        assert(q.ready==(second||q.mode==STOP));
        assert(q.waits==second);
        if (q.mode==BIND||!got) assert(!q.writes);
        else {
            assert(q.writes==2 && !strncmp(q.text,mrd_storage_program_v1,strlen(mrd_storage_program_v1)));
            if (got==MRD_STORAGE_CLOCK) assert(strstr(q.text,"deadline"));
            if (got==MRD_STORAGE_IO) assert(strstr(q.text,"observation read failed"));
        }
    }
    printf("%s host only: runs=%u failed=%u\n",mrd_storage_program_v1,runs,errors);
    return errors?1:0;
}
