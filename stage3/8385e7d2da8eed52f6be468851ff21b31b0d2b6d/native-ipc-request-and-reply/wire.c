#include <meridian/native.h>
typedef struct meridian_native_call_v1 Call;
typedef struct meridian_native_reply_v1 Reply;

#ifdef BARE
/* Compile an independent, freestanding consumer with the SDK flags. */
int consume(uint32_t op, uint64_t h, uint64_t va, uint64_t n, uint64_t d, Reply r, uint32_t *out)
{
    Call call;
    return meridian_native_ipc_request_v1(op,h,va,n,d,&call) &&
           meridian_native_unpack_ipc_v1(call,r,out);
}
#else
#include <os/native_abi.h>
#include <assert.h>
#include <stdio.h>
#include <string.h>
#ifdef __cplusplus
extern "C" {
#endif
Call rust_request(uint32_t,uint64_t,uint64_t,uint64_t,uint64_t);
uint32_t rust_unpack(Call,Reply);
#ifdef __cplusplus
}
#endif
static unsigned built,rejected,accepted,not_counts;
enum { SEND = MERIDIAN_NATIVE_SEND_V1, RECV = MERIDIAN_NATIVE_RECV_V1 };

static void result(Call q, uint64_t status, uint64_t value, uint32_t count)
{
    Reply r = {status,value};
    uint32_t out = UINT32_MAX;
    assert(!meridian_native_unpack_ipc_v1(q,r,NULL));
    assert(meridian_native_unpack_ipc_v1(q,r,&out)==!!count);
    assert(out==(count ? count : UINT32_MAX) && rust_unpack(q,r)==count);
    if (count) ++accepted;
    else ++not_counts;
}

static void check(uint32_t op, uint64_t h, uint64_t addr, uint64_t bytes, uint64_t d)
{
    const Call original = {5,4,3,2,1}, none = {0,0,0,0,0};
    Call q = original, raw = meridian_native_request_v1(op,h,addr,bytes,d);
    Call rust = rust_request(op,h,addr,bytes,d);
    struct os_native_plan_v1 p = os_native_decode_v1(raw);
    int allowed = (op==SEND || op==RECV) && p.status==0;
    assert(!meridian_native_ipc_request_v1(op,h,addr,bytes,d,NULL));
    assert(meridian_native_ipc_request_v1(op,h,addr,bytes,d,&q)==allowed);
    if (!allowed) {
        assert(!memcmp(&q,&original,sizeof q) && !memcmp(&rust,&none,sizeof rust));
        result(raw,0,bytes,0);
        result(raw,0,1,0);
        ++rejected;
        return;
    }
    assert(!memcmp(&q,&raw,sizeof q) && !memcmp(&rust,&raw,sizeof rust));
    assert(p.operation==op && p.subject==h && p.direction==(op==SEND?1u:2u) &&
           p.deadline==d && p.address==addr && p.bytes==bytes && p.inherit==0);
    ++built;
    for (uint64_t v=0; v<=65; ++v) {
        const Reply r={0,v};
        int valid = op==SEND ? v==bytes : v>=1 && v<=64;
        assert(os_native_reply_valid_v1(q,r)==valid);
        result(q,0,v,valid ? (uint32_t)v : 0);
    }
    result(q,0,UINT64_MAX,0);
    result(q,0,(UINT64_C(1)<<32)|bytes,0);
    for (uint64_t status=1; status<=MERIDIAN_NATIVE_RETRY_V1; ++status) {
        Reply r={status,0};
        assert(os_native_reply_valid_v1(q,r)); /* valid error, never a count */
        result(q,status,0,0);
        result(q,status,bytes,0);
    }
    result(q,UINT64_MAX,1,0);
    q.selector^=UINT64_C(1)<<32;
    result(q,0,bytes,0);
}
#define EACH(i,list) for (size_t i=0; i<sizeof(list)/sizeof((list)[0]); ++i)
int main(void)
{
    const uint64_t d[]={0,1,UINT64_C(0x1234567887654321),UINT64_MAX-1,UINT64_MAX};
    const uint64_t h[]={0,1,UINT64_C(0x9876543210000001),UINT64_MAX};
    const uint32_t op[]={SEND,RECV};
    EACH(i,d) EACH(j,h) EACH(k,op) for (uint64_t n=0; n<=65; ++n) {
        check(op[k],h[j],0,n,d[i]);
        check(op[k],h[j],1,n,d[i]);
        check(op[k],h[j],UINT64_C(0x100000fff),n,d[i]);
        check(op[k],h[j],UINT64_MAX-n,n,d[i]);
        if (n) check(op[k],h[j],UINT64_MAX-n+1,n,d[i]);
    }
    for (uint32_t o=0; o<=13; ++o) check(o,1,4,64,0);
    check(UINT32_MAX,1,4,64,0);
    check(SEND,1,4,UINT64_C(0x100000001),0);
    check(RECV,1,4,UINT64_C(0x100000040),0);
    check(SEND,1,1,UINT64_MAX,0);
    printf("PASS wire requests=%u accepted=%u rejected=%u replies=%u counts=%u not_counts=%u\n",
           built+rejected,built,rejected,accepted+not_counts,accepted,not_counts);
}
#endif
