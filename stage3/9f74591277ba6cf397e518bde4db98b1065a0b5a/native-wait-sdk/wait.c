#include <os/native_abi.h>
#include <stddef.h>
#include <assert.h>
#include <stdio.h>

typedef struct meridian_native_call_v1 Call;
typedef struct meridian_native_reply_v1 Reply;
typedef struct meridian_native_exit_v1 Exit;
#ifdef __cplusplus
extern "C" {
#endif
int rs_deadline(Reply, uint64_t, uint64_t *);
int rs_request(Reply, uint64_t, uint64_t, Call *);
int rs_result(Reply, Exit *);
void rules(uint64_t);
#ifdef __cplusplus
}
#endif
#define LEN(a) (sizeof(a) / sizeof((a)[0]))
#define EACH(i,a) for(size_t i = 0; i < LEN(a); ++i)
#define MAX UINT64_MAX
static unsigned spans, finite, requests, accepted, responses;
static const uint64_t statuses[] = {0,1,11,12,16,17,UINT64_C(1)<<32,MAX};
static const uint64_t top = UINT64_C(1)<<63;
static const uint64_t hi = UINT64_C(1)<<32;

static void check_call(Call q, uint64_t child, uint64_t deadline) {
    assert(q.selector == (MERIDIAN_NATIVE_TAG_V1 | 5));
    assert(q.a==child && q.b==deadline && !q.c && !q.d);
    struct os_native_plan_v1 p = os_native_decode_v1(q);
    assert(!p.status && p.operation==5 && p.subject==child && p.deadline==deadline);
    assert(!p.address && !p.bytes && !p.direction && !p.inherit);
}
static void deadlines(void) {
    const uint64_t now[] = {0,1,2,100,INT32_MAX,INT32_MAX+UINT64_C(1),hi-1,hi,top-1,top,
                            MAX-302,MAX-301,MAX-300,MAX-299,MAX-2,MAX-1,MAX};
    EACH(i,now) {
        uint64_t gap=MAX-now[i];
        const uint64_t span[]={0,1,2,3,98,99,100,299,300,301,hi-1,hi,top-1,top,MAX-1,MAX,
                               gap ? gap-1 : 0,gap,now[i] ? gap+1 : MAX};
        EACH(j,span) EACH(k,statuses) {
            Reply ticks={statuses[k], now[i]};
            __uint128_t end = (__uint128_t)now[i]+span[j];
            int ok = !ticks.status && span[j]>0 && end<MAX;
            uint64_t a=42, b=73;
            assert(!meridian_native_deadline_after_ticks_v1(ticks,span[j],NULL));
            assert(meridian_native_deadline_after_ticks_v1(ticks,span[j],&a)==ok);
            assert(rs_deadline(ticks,span[j],&b)==ok);
            ++spans;
            if (!ok) { assert(a==42 && b==73); continue; }
            assert(a==end && b==end && a>now[i] && a<MAX);
            rules(a);
            Reply info={0,47};
            Call q;
            assert(meridian_native_wait_request_v1(info,top+3,a,&q));
            check_call(q,top+3,a);
            Call retry;
            assert(rs_request(info,top+3,a,&retry));
            check_call(retry,top+3,a);
            ++finite;
        }
    }
}
static void gate(void) {
    const uint64_t ids[]={0,1,hi-1,hi,top,top+19,MAX};
    const uint64_t ends[]={0,1,99,100,101,hi,top,MAX-1,MAX};
    Call op=meridian_native_request_v1(MERIDIAN_NATIVE_INFO_V1,0,0,0,0);
    for(unsigned mask=0;mask<64;++mask) for(unsigned high=0;high<2;++high) {
        EACH(k,statuses) EACH(i,ids) EACH(j,ends) {
            Reply info={statuses[k],mask | (high ? (top | 4096) : 0)};
            int ok=!info.status && os_native_reply_valid_v1(op,info) &&
                   (info.value & (1u << MERIDIAN_NATIVE_WAIT_V1)) && ids[i];
            Call a={7,8,9,10,11}, b={17,18,19,20,21};
            assert(!meridian_native_wait_request_v1(info,ids[i],ends[j],NULL));
            assert(meridian_native_wait_request_v1(info,ids[i],ends[j],&a)==ok);
            assert(rs_request(info,ids[i],ends[j],&b)==ok);
            ++requests;
            if (!ok) {
                assert(a.selector==7 && a.a==8 && a.b==9 && a.c==10 && a.d==11);
                assert(b.selector==17 && b.a==18 && b.b==19 && b.c==20 && b.d==21);
                continue;
            }
            check_call(a,ids[i],ends[j]); check_call(b,ids[i],ends[j]);
            ++accepted;
        }
    }
}
static void replies(void) {
    const uint64_t end[]={0,99,100,101,MAX-1,MAX};
    const uint64_t reason[]={0,1,2,3,4,UINT32_MAX};
    const uint64_t code[]={0,1,INT32_MAX,INT32_MAX+UINT64_C(1),UINT32_MAX};
    const uint64_t errors[]={0,1,9,10,11,12,16,17,hi,MAX};
    Reply info={0,63};
    EACH(i,end) {
        Call q;
        assert(meridian_native_wait_request_v1(info,MAX,end[i],&q));
        EACH(j,reason) EACH(k,code) EACH(l,errors) {
            Reply r={errors[l],(reason[j]<<32)|code[k]};
            Exit a={19,20}, b={21,22};
            int ok=!r.status && (reason[j]==1 || ((reason[j]==2 || reason[j]==3) && !code[k]));
            assert(os_native_reply_valid_v1(q,r)==(ok || (r.status && r.status<=16 && !r.value)));
            assert(meridian_native_unpack_wait_v1(r,&a)==ok && rs_result(r,&b)==ok);
            if (ok) {
                assert(a.reason==reason[j] && a.code==code[k]);
                assert(b.reason==reason[j] && b.code==code[k]);
            } else assert(a.reason==19 && a.code==20 && b.reason==21 && b.code==22);
            ++responses;
        }
    }
}
int main(void) {
    deadlines(); gate(); replies();
    printf("PASS spans=%u finite=%u request=%u accepted=%u reply=%u\n",
           spans,finite,requests,accepted,responses);
    return 0;
}
