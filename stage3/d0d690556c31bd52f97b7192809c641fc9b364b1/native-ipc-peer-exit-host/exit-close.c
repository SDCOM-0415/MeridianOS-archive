/* Kernel-level lifetime test only. The host scheduler models one BSP
 * transition in a park; no target image or user task is executed. */
#include "native_channel.h"
#include <os/ipc.h>
#include <os/scheduler.h>
#include <os/user_space.h>
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct os_user_space_v1 Space;
typedef struct meridian_native_handles_v1 Handles;
typedef struct os_process_native_packet_v1 Packet;
typedef struct os_process_native_transaction_v1 Tx;
typedef struct { uint64_t principal,local; uint32_t side,reserved; } Lease;
typedef struct { uint64_t entry,top; uint32_t pages,reserved; } Place;
typedef struct { Lease lease; uint64_t ep,grant,address; uint32_t bytes,reserved; } Move;
typedef struct { uint32_t status,bytes; } Receipt;
enum { EMPTY_EXIT, FULL_EXIT, DRAIN, WAIT_FIRST, CANCEL_FIRST, TIMEOUT_FIRST, RETRY_FREE,
       EXPLICIT_CLOSE, COUNT };
static const uint8_t image[] = {1}, start[] = {1,0,11,0,1,0,0,0,1,0,'x'};
static const uint64_t client_deadline = 793;
const uint32_t os_process_tick_hz_v1=100;
static uint64_t current=1, last_task=17, generation=100, pending, last_local;
static unsigned depth, mode, rounds, released, attempts, wakes, cancels, drain_count;
static struct {
    uint64_t parent,child,ptask,ctask;
    const void *park;
    unsigned code, stages, collected, fail_free;
} w;
struct placement {
    Space id;
    uint64_t task;
    const void *reaper;
    bool live;
};
static struct placement maps[2];
static struct placement *find(Space id) {
    for (unsigned i=0; i<2; ++i)
        if(maps[i].live && maps[i].id.token==id.token && maps[i].id.owner==id.owner) return &maps[i];
    abort();
}
_Noreturn void os_panic(const char *reason) {fprintf(stderr,"unexpected panic: %s\n",reason); abort();}
uint64_t os_thread_current_v1(void){return current;}
bool os_scheduler_service_context_v1(void){return current==1;}
bool os_preempt_disable_v1(void){++depth;return true;}
bool os_preempt_enable_v1(void){assert(depth);--depth;return true;}
bool os_thread_can_park_v1(void){return depth==1;}
uint64_t os_scheduler_process_start_v1(void){abort();}
uint64_t os_scheduler_process_collect_v1(void){
    assert(current==1 && depth==1);
    uint64_t task=pending;
    pending=0;
    if(task==w.ctask && task)++w.collected;
    return task;
}
struct os_user_space_result_v1 os_user_space_create_v1(const void *owner,const uint8_t *d,size_t n) {
    assert(owner && d==image && n==sizeof image && depth==1);
    struct placement *m=&maps[current==1?0:1];
    assert(!m->live);
    *m=(struct placement){.live=true,.id={owner,++generation}};
    return (struct os_user_space_result_v1){.space=m->id};
}
struct os_user_space_info_v1 os_user_space_query_v1(Space id){
    assert(!find(id)->task);
    return (struct os_user_space_info_v1){.root=1,.entry=4096,.stack_top=65536,.stack_pages=4};
}
uint32_t os_user_copy_to_v1(Space id,uint64_t address,size_t bytes,struct os_user_buffer_v1 b){
    assert(!find(id)->task && address==65456 && bytes==80);
    struct meridian_native_entry_v1 entry;
    memcpy(&entry,b.data,sizeof entry);
    assert(entry.bytes==75 && entry.pid && entry.tick_hz==100);
    return 0;
}
uint64_t os_user_space_native_start_v1(Space id,const void *owner,const void *reaper){
    (void)id;(void)owner;(void)reaper;abort();
}
uint64_t os_user_space_native_channel_start_v1(Space id,const void *owner,const void *reaper,Lease lease){
    struct placement *m=find(id);
    assert(!m->task && lease.local && lease.principal && !lease.reserved);
    assert(lease.side==1 || lease.side==2);
    assert(owner && reaper && owner!=id.owner && depth==1);
    m->id.owner=owner;m->reaper=reaper;m->task=++last_task;
    return m->task;
}
Place os_user_space_native_current_v1(Space id,uint64_t task){
    assert(find(id)->task==task && task==current && depth==1);
    return (Place){4096,65536,4,0};
}
Receipt os_user_space_native_message_v1(Space id,uint64_t task,Move move){
    (void)id;(void)task;(void)move;abort(); /* by-value path only */
}
bool os_user_space_destroy_v1(Space id){(void)id;abort();}
bool os_user_space_native_release_v1(Space id,const void *reaper){
    struct placement *m=find(id);
    assert(m->task!=current && m->reaper==reaper && depth==1);
    ++attempts;
    if(m==&maps[1] && w.fail_free){--w.fail_free;return false;}
    m->live=false;++released;return true;
}
bool os_thread_wake_v1(uint64_t task,const void *queue,bool cancel){
    assert(depth==1);
    if(task!=w.ptask || !w.park || queue!=w.park || w.code) return false;
    w.code=cancel?OS_PARK_CANCEL:OS_PARK_WAKE;
    if(cancel)++cancels;else ++wakes;
    return true;
}
static void collect(uint64_t task){
    assert(!depth && !pending && current==1);
    pending=task;
    assert(os_process_poll_v1() && !pending);
    assert(!os_process_poll_v1());
}
static Packet exchange(uint64_t h,uint32_t op,uint64_t deadline,uint8_t value,unsigned status){
    Tx t={.handle=h,.deadline=deadline,.operation=op,.bytes=op==MERIDIAN_NATIVE_CLOSE_V1?0:
           (op==MERIDIAN_NATIVE_RECV_V1?64:1)};
    t.data[0]=value;
    Packet p=os_process_native_channel_exchange_v1(t);
    assert(p.result.status==status);
    assert(p.result.value==((op==MERIDIAN_NATIVE_CLOSE_V1||status)?0u:1u));
    for(unsigned i=0;i<64;++i)
        assert(p.data[i]==((i==0 && op==MERIDIAN_NATIVE_RECV_V1 && !status)?value:0));
    return p;
}
static uint32_t peer(void){
    assert(!depth && current==w.ctask && os_process_current_v1()==w.child);
    Handles h=os_process_native_channel_handles_v1();
    if(mode==FULL_EXIT) assert(h.recv && !h.send);
    else assert(h.send && !h.recv);
    if(mode==DRAIN)
        for(unsigned i=1;i<=8;++i) exchange(h.send,MERIDIAN_NATIVE_SEND_V1,0,i,0);
    if(mode==EXPLICIT_CLOSE) {
        exchange(h.send,MERIDIAN_NATIVE_CLOSE_V1,0,0,0);
        exchange(h.send,MERIDIAN_NATIVE_CLOSE_V1,0,0,MERIDIAN_NATIVE_HANDLE_V1);
    }
    return 91;
}
enum os_park_result_v1 os_thread_park_v1(const void *queue,uint64_t deadline){
    assert(depth==1 && current==w.ptask && queue && !w.park && deadline==client_deadline);
    w.park=queue;w.code=0; ++w.stages;
    depth=0;current=1;
    if(mode==WAIT_FIRST || mode==DRAIN) assert(!os_process_native_channel_cancel_v1(w.parent));
    else assert(!os_process_cancel_wait_v1(w.child));
    if(mode==CANCEL_FIRST && w.stages==1) {
        assert(os_process_native_channel_cancel_v1(w.parent));
        assert(!os_process_native_channel_cancel_v1(w.parent));
    } else if(mode==TIMEOUT_FIRST && w.stages==1) {
        w.code=OS_PARK_TIMEOUT;
    } else {
        current=w.ctask;
        os_process_run_v1();
        assert(depth==0 && !pending);
        if(mode==EXPLICIT_CLOSE) assert(w.code==OS_PARK_WAKE);
        else assert(!w.code); /* Return alone does not detach or release. */
        current=1;collect(w.ctask);
        assert(w.code==OS_PARK_WAKE && w.collected==1);
    }
    assert(w.code && !depth);
    current=w.ptask;depth=1;w.park=NULL;
    return (enum os_park_result_v1)w.code;
}
static uint32_t client(void){
    assert(current==w.ptask && !depth && os_process_current_v1()==w.parent);
    Handles h=os_process_native_channel_handles_v1();
    assert(h.send && h.recv && h.send>last_local && h.recv>last_local);
    last_local=h.send>h.recv?h.send:h.recv;
    Handles inherit={0};
    if(mode==FULL_EXIT) inherit.recv=h.recv;else inherit.send=h.send;
    struct os_process_start_v1 child=os_process_native_channel_inherit_v1(
        image,sizeof image,start,sizeof start,peer,inherit);
    assert(!child.status && child.pid && child.pid!=w.parent);
    w.child=child.pid;w.ctask=maps[1].task;
    assert(os_process_wait_v1(w.child,0).status==OS_PROCESS_PENDING);
    if(mode==FULL_EXIT){
        for(unsigned i=1;i<=8;++i) exchange(h.send,MERIDIAN_NATIVE_SEND_V1,0,i,0);
        exchange(h.send,MERIDIAN_NATIVE_SEND_V1,0,9,MERIDIAN_NATIVE_AGAIN_V1);
        exchange(h.send,MERIDIAN_NATIVE_SEND_V1,client_deadline,9,MERIDIAN_NATIVE_CLOSED_V1);
    } else if(mode!=WAIT_FIRST && mode!=DRAIN) {
        exchange(h.recv,MERIDIAN_NATIVE_RECV_V1,0,0,MERIDIAN_NATIVE_AGAIN_V1);
        if(mode==CANCEL_FIRST || mode==TIMEOUT_FIRST)
            exchange(h.recv,MERIDIAN_NATIVE_RECV_V1,client_deadline,0,
                mode==CANCEL_FIRST?MERIDIAN_NATIVE_CANCELLED_V1:MERIDIAN_NATIVE_TIMEOUT_V1);
        exchange(h.recv,MERIDIAN_NATIVE_RECV_V1,client_deadline,0,MERIDIAN_NATIVE_CLOSED_V1);
    }
    if(mode==RETRY_FREE) assert(os_process_wait_v1(w.child,0).status==OS_PROCESS_RETRY);
    struct os_process_wait_v1 result=os_process_wait_v1(w.child,
        (mode==WAIT_FIRST || mode==DRAIN)?client_deadline:0);
    assert(!result.status && result.reason==OS_PROCESS_RETURNED && result.value==91);
    assert(os_process_wait_v1(w.child,0).status==OS_PROCESS_INVALID);
    if(mode==DRAIN){
        for(unsigned i=1;i<=8;++i){exchange(h.recv,MERIDIAN_NATIVE_RECV_V1,0,i,0);++drain_count;}
    }
    if(mode!=FULL_EXIT)exchange(h.recv,MERIDIAN_NATIVE_RECV_V1,0,0,MERIDIAN_NATIVE_CLOSED_V1);
    return 92;
}
int main(void){
    for(unsigned rep=0;rep<32;++rep)for(mode=0;mode<COUNT;++mode){
        memset(&w,0,sizeof w);
        unsigned before=wakes;
        w.fail_free=mode==RETRY_FREE?2:0;
        struct os_process_start_v1 r=os_process_native_channel_open_v1(
            image,sizeof image,start,sizeof start,client,mode==FULL_EXIT?1:2);
        assert(!r.status && r.pid);w.parent=r.pid;w.ptask=maps[0].task;
        current=w.ptask;os_process_run_v1();current=1;
        collect(w.ptask);
        struct os_process_wait_v1 result=os_process_wait_v1(w.parent,0);
        assert(!result.status && result.reason==OS_PROCESS_RETURNED && result.value==92);
        assert(!os_process_child_after_v1(0) && !maps[0].live && !maps[1].live && !depth);
        assert(w.stages==1+(unsigned)(mode==CANCEL_FIRST || mode==TIMEOUT_FIRST));
        assert(w.collected==1 && wakes-before==1 && !w.fail_free);
        ++rounds;
    }
    uint64_t ids[OS_IPC_PRINCIPALS_V1];
    for(unsigned i=0;i<OS_IPC_PRINCIPALS_V1;++i){
        struct os_ipc_token_v1 r=os_ipc_register_v1();assert(!r.status && r.token);ids[i]=r.token;
    }
    assert(os_ipc_register_v1().status==OS_IPC_LIMIT);
    for(unsigned i=0;i<OS_IPC_PRINCIPALS_V1;++i)assert(!os_ipc_retire_v1(ids[i]));
    assert(rounds==256 && wakes==256 && cancels==32 && released==512 && attempts==576 && drain_count==256);
    printf("rounds=%u wake=%u cancel=%u drained=%u releases=%u retries=%u principals=%u OK\n",
        rounds,wakes,cancels,drain_count,released,attempts-released,OS_IPC_PRINCIPALS_V1);
}
