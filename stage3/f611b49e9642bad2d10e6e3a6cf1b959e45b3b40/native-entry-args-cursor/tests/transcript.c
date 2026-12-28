/* Host-only observations of the two mrdargs C routines. No target entry,
 * trap, service table, credentials, scheduler, PTY or storage. */
#include <assert.h>
#include <stdio.h>
#include <string.h>
#include <os/native_abi.h>
#include <meridian/start_pack.h>
typedef struct meridian_native_entry_v1 Entry;
typedef struct meridian_native_call_v1 Call;
typedef struct meridian_native_reply_v1 Reply;
typedef struct meridian_start_field_v1 Field;
typedef struct { Entry h; uint8_t data[4096]; } Record;
typedef uint32_t (*Fn)(const Entry *,uint32_t);
extern uint32_t before(const Entry *,uint32_t);
extern uint32_t before_ipc(const Entry *,uint32_t);
extern uint32_t after(const Entry *,uint32_t);
extern uint32_t after_ipc(const Entry *,uint32_t);

static unsigned scans,cases,success,old_total,new_total;
extern struct meridian_start_result_v1 __real_meridian_start_arg_v1(const uint8_t *,size_t,size_t);
struct meridian_start_result_v1 __wrap_meridian_start_arg_v1(const uint8_t *p,size_t n,size_t i)
{
    ++scans;
    return __real_meridian_start_arg_v1(p,n,i);
}

enum { GOOD,NO_WRITE,OTHER_PID,WRITE_ERROR,SEND_ERROR,CLOSE_ERROR,EARLY_REJECT };
static unsigned error;
static size_t chunk;
static struct {
    uint8_t output[4096],ops[4200];
    size_t bytes,nops;
    uint64_t receipt;
    unsigned sent,closed;
} trace;
enum { PID=99,OUT=55,SEND=66 };

Reply mrd_args_call_v1(const Call *q)
{
    assert(error!=EARLY_REJECT);
    struct os_native_plan_v1 p=os_native_decode_v1(*q);
    assert(!p.status && trace.nops<sizeof trace.ops);
    trace.ops[trace.nops++]=(uint8_t)p.operation;
    Reply r={0,0};
    switch(p.operation) {
    case MERIDIAN_NATIVE_INFO_V1:
        assert(trace.nops==1);
        r.value=15 | (1<<MERIDIAN_NATIVE_SEND_V1) | (1<<MERIDIAN_NATIVE_CLOSE_V1);
        if(error!=NO_WRITE) r.value|=1<<MERIDIAN_NATIVE_WRITE_V1;
        break;
    case MERIDIAN_NATIVE_PID_V1:
        assert(trace.nops==2);
        r.value=PID+(error==OTHER_PID);
        break;
    case MERIDIAN_NATIVE_WRITE_V1: {
        assert(trace.nops>2 && p.subject==OUT && p.deadline==UINT64_MAX &&
               p.direction==OS_NATIVE_FROM_USER_V1 && !trace.sent);
        if(error==WRITE_ERROR) { r.status=MERIDIAN_NATIVE_IO_V1; break; }
        size_t n=p.bytes<chunk?p.bytes:chunk;
        assert(n && n<=sizeof trace.output-trace.bytes);
        memcpy(trace.output+trace.bytes,(const void *)(uintptr_t)p.address,n);
        trace.bytes+=n;
        r.value=n;
        break;
    }
    case MERIDIAN_NATIVE_SEND_V1:
        assert(p.subject==SEND && p.direction==OS_NATIVE_FROM_USER_V1 && !p.deadline &&
               p.bytes==8 && !trace.sent++);
        memcpy(&trace.receipt,(const void *)(uintptr_t)p.address,8);
        if(error==SEND_ERROR) r.status=MERIDIAN_NATIVE_CLOSED_V1;
        else r.value=8;
        break;
    case MERIDIAN_NATIVE_CLOSE_V1:
        assert(p.subject==SEND && trace.sent==1 && !trace.closed++);
        if(error==CLOSE_ERROR) r.status=MERIDIAN_NATIVE_HANDLE_V1;
        break;
    default: assert(0);
    }
    assert(os_native_reply_valid_v1(*q,r));
    return r;
}

static _Alignas(16) Record rec;
static uint8_t input[4096],raw[4096],want[4096];
static Field args[64];
static const Field env[]={{(const uint8_t *)"A=",2},{(const uint8_t *)"X=v=v",5}};
static size_t want_n,argc;
static void prepare(size_t na,int send,int maximum)
{
    argc=na;
    want_n=0;
    for(size_t i=0;i<na;++i) {
        size_t n= i ? (i%6 ? i%43 : 0) : 1;
        if(maximum && i) n=4083;
        args[i]=(Field){input,n};
        if(i) {
            assert(want_n+n+1<=sizeof want);
            memcpy(want+want_n,input,n);
            want_n+=n;
            want[want_n++]='\n';
        }
    }
    struct meridian_start_pack_result_v1 p=meridian_start_pack_v1(
        raw,sizeof raw,args,na,env,maximum?0:2);
    assert(!p.status);
    struct os_native_binding_v1 b={PID,100,0,{0,OUT,0,send?SEND:0,0}};
    struct os_native_prepared_v1 ready=os_native_prepare_v1(b,raw,p.size,(uint8_t *)&rec,sizeof rec);
    assert(!ready.status && ready.argc==na && ready.bytes==rec.h.bytes);
    if(maximum) assert(ready.bytes==4160);
}

static void compare(int ipc,size_t limit,unsigned fail)
{
    Fn old=ipc?before_ipc:before;
    Fn current=ipc?after_ipc:after;
    uint8_t prior[sizeof trace],copy[sizeof rec];
    memcpy(copy,&rec,sizeof rec);
    chunk=limit;
    error=fail;
    uint32_t expected=fail==GOOD?0:fail==WRITE_ERROR?1:125;
    scans=0; memset(&trace,0,sizeof trace);
    assert(old(&rec.h,rec.h.bytes)==expected);
    assert(!memcmp(copy,&rec,sizeof rec));
    unsigned was=scans;
    memcpy(prior,&trace,sizeof trace);
    scans=0; memset(&trace,0,sizeof trace);
    assert(current(&rec.h,rec.h.bytes)==expected);
    assert(!memcmp(copy,&rec,sizeof rec) && !memcmp(prior,&trace,sizeof trace));
    assert(scans<=1);
    if(fail==GOOD) {
        assert(scans==1 && was==argc);
        ++success;
        old_total+=was;
        new_total+=scans;
        assert(trace.bytes==want_n && !memcmp(trace.output,want,want_n));
        if(rec.h.handles.send) {
            uint64_t receipt=UINT64_C(0x3141524d) | ((uint64_t)(argc-1)<<32) | ((uint64_t)want_n<<48);
            assert(trace.sent==1 && trace.closed==1 && trace.receipt==receipt);
        } else assert(!trace.sent && !trace.closed);
    } else if(fail==EARLY_REJECT) {
        assert(!trace.nops);
    } else if(fail==NO_WRITE || fail==OTHER_PID || fail==WRITE_ERROR) {
        assert(!trace.bytes && !trace.sent && !trace.closed);
    } else if(fail==SEND_ERROR) {
        assert(trace.sent && !trace.closed);
    } else assert(trace.sent && trace.closed);
    ++cases;
}
int main(void)
{
    for(size_t i=0;i<sizeof input;++i) input[i]=(uint8_t)(1+(i+240)%255);
    const size_t chunks[]={1,7,64,256};
    for(int mode=0;mode<3;++mode) {
        int ipc=mode!=0,send=mode==2;
        for(size_t i=1;i<=64;++i) {
            prepare(i,send,0);
            for(size_t k=0;k<4;++k) compare(ipc,chunks[k],GOOD);
        }
        prepare(2,send,1);
        for(size_t k=0;k<4;++k) compare(ipc,chunks[k],GOOD);
        prepare(5,send,0);
        compare(ipc,64,NO_WRITE);
        compare(ipc,64,OTHER_PID);
        compare(ipc,64,WRITE_ERROR);
        if(send) { compare(ipc,64,SEND_ERROR); compare(ipc,64,CLOSE_ERROR); }
        rec.h.handles.input=71; compare(ipc,64,EARLY_REJECT);
        rec.h.handles.input=0; rec.h.handles.error=72; compare(ipc,64,EARLY_REJECT);
        rec.h.handles.error=0; rec.h.handles.recv=73; compare(ipc,64,EARLY_REJECT);
        rec.h.handles.recv=0; rec.h.handles.send=ipc?OUT:SEND; compare(ipc,64,EARLY_REJECT);
        rec.h.handles.output=0; compare(ipc,64,EARLY_REJECT);
        prepare(5,send,0);
        rec.data[rec.h.bytes-65]=0; compare(ipc,64,EARLY_REJECT); /* malformed last variable */
        prepare(5,send,0);
        --rec.h.bytes; compare(ipc,64,EARLY_REJECT);
        prepare(5,send,0);
        rec.h.tick_hz=0; compare(ipc,64,EARLY_REJECT);
    }
    printf("PASS host mrdargs transcript pairs=%u success=%u rejected_or_error=%u "
           "full_arg_lookups=%u->%u\n",cases,success,cases-success,old_total,new_total);
}
