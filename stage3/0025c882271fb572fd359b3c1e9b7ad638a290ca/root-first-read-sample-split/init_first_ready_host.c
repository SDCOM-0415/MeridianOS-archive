/* Host-only rehearsal of fixed init's launch order. No scheduler, credentials or I/O. */
#include <assert.h>
#include <stddef.h>
#include <stdint.h>
#include <stdalign.h>
#include <stdio.h>
#include <string.h>
#include "init.h"
#include <meridian/start_pack.h>

typedef struct meridian_native_reply_v1 Reply;
typedef struct meridian_native_call_v1 Call;
static const uint64_t start = 20000;
static uint64_t tick, delay;
static unsigned kind, spawned, ready_recv, mount_waited, reap, stop_sent, downstream;
static const struct mrd_init_binding_v1 b[3] = {
    {10, 11, 12, 13, 14}, {20, 21, 22, 23, 24}, {30, 31, 32, 33, 34}
};
static Reply answer(uint64_t status, uint64_t value) { return (Reply){status,value}; }

Reply mrd_init_call_v1(const Call *x) {
    assert((x->selector & UINT64_C(0xffffffff00000000))==MERIDIAN_NATIVE_TAG_V1);
    switch ((unsigned)x->selector) {
    case MERIDIAN_NATIVE_INFO_V1: return answer(0,0x73f);
    case MERIDIAN_NATIVE_PID_V1: return answer(0,42);
    case MERIDIAN_NATIVE_TICKS_V1: return answer(0,tick);
    case MERIDIAN_NATIVE_WRITE_V1:
        assert(x->a==3 && x->c && x->c<=256 && !x->d);
        return answer(0,x->c);
    case MERIDIAN_NATIVE_RECV_V1:
        assert(x->b && x->c==MERIDIAN_NATIVE_IPC_BYTES_V1);
        if (x->a==5) { assert(!x->d); return answer(MERIDIAN_NATIVE_AGAIN_V1,0); }
        assert(x->a==b[0].ready_recv && spawned==1 && !ready_recv++);
        assert(x->d==start+500); /* init sets the bound before SPAWN */
        if (kind==1 || tick>=x->d) return answer(MERIDIAN_NATIVE_TIMEOUT_V1,0);
        if (kind==4) return answer(MERIDIAN_NATIVE_CLOSED_V1,0);
        if (kind==5) return answer(MERIDIAN_NATIVE_CANCELLED_V1,0);
        if (kind==6) return answer(MERIDIAN_NATIVE_AGAIN_V1,0);
        memcpy((void *)(uintptr_t)x->b,kind==2 ? "ready-v2" : "ready-v1",8);
        return answer(0,kind==3 ? 7 : 8);
    case MERIDIAN_NATIVE_SPAWN_V1:
        if (!spawned++) {
            assert(x->a==b[0].image && !ready_recv && !downstream);
            tick+=delay; /* synthetic time spent until SPAWN replies */
            return answer(0,100);
        }
        assert(spawned==2 && x->a==b[1].image && ready_recv==1 && mount_waited>0 && !stop_sent);
        ++downstream; /* Do not execute a second service even on the positive control. */
        return answer(MERIDIAN_NATIVE_DENIED_V1,0);
    case MERIDIAN_NATIVE_SEND_V1:
        assert(x->a==b[0].stop_send && x->c==7 && x->d==tick+500);
        assert(!memcmp((void *)(uintptr_t)x->b,"stop-v1",7) && !stop_sent++);
        return answer(0,7);
    case MERIDIAN_NATIVE_WAIT_V1:
        assert(x->a==100);
        if (!x->b) {
            ++mount_waited;
            return kind==7 ? answer(0,UINT64_C(1)<<32) : answer(MERIDIAN_NATIVE_AGAIN_V1,0);
        }
        assert(x->b==tick+500 && stop_sent==1 && !reap++);
        return answer(0,UINT64_C(1)<<32);
    default: assert(0); return answer(1,0);
    }
}

int main(void) {
    alignas(16) struct { struct meridian_native_entry_v1 header; uint8_t args[64]; } e;
    const struct meridian_start_field_v1 arg={(const uint8_t*)"/sbin/init",10};
    const unsigned delays[]={0,99,100,101,499,500,501};
    const unsigned ticks=100;
    unsigned cases=0, receipt=0, blocked=0;
    for (unsigned m=0;m<8;++m) for (size_t i=0;i<sizeof delays/sizeof *delays;++i) {
        memset(&e,0,sizeof e);
        const struct meridian_start_pack_result_v1 p=meridian_start_pack_v1(e.args,sizeof e.args,&arg,1,NULL,0);
        assert(!p.status && p.size>0);
        e.header=(struct meridian_native_entry_v1){MERIDIAN_NATIVE_TAG_V1,64+p.size,ticks,42,{1,2,3,4,5}};
        tick=start;delay=delays[i];kind=m;
        spawned=ready_recv=mount_waited=reap=stop_sent=downstream=0;
        unsigned got=mrd_init_v1(&e.header,e.header.bytes,b), want=MRD_INIT_READY;
        if (delay<500 && m==0) want=MRD_INIT_SPAWN;
        if (delay<500 && m==5) want=MRD_INIT_CANCELLED;
        if (delay<500 && m==7) want=MRD_INIT_CHILD;
        assert(got==want && ready_recv==1);
        assert(downstream==(want==MRD_INIT_SPAWN));
        assert(spawned==1+downstream);
        assert(stop_sent==(want!=MRD_INIT_CHILD) && reap==stop_sent);
        ++cases;
        receipt+=downstream;
        blocked+=!downstream;
        printf("mode=%u spawn_delay=%llu ready_bound=%llu result=%u further_spawn=%u stop=%u reap=%u\n",
            m,(unsigned long long)delay,(unsigned long long)start+500,got,downstream,stop_sent,reap);
    }
    printf("PASS cases=%u next_spawn_after_receipt_and_live=%u next_spawn_blocked=%u\n",cases,receipt,blocked);
}
