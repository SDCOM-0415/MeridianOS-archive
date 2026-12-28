#include <assert.h>
#include <stdio.h>
#include <os/native_abi.h>
typedef struct meridian_native_call_v1 Call;
typedef struct meridian_native_reply_v1 Reply;
enum {OP=MERIDIAN_NATIVE_SLEEP_UNTIL_V1};
static void verify(Call c,uint64_t end,uint32_t status) {
    struct os_native_plan_v1 p=os_native_decode_v1(c);
#ifndef TEST_SLEEP
    (void)status;
    status=MERIDIAN_NATIVE_UNKNOWN_V1;
#endif
    assert(p.status==status);
    if(status) {
        const Reply reply={status,0};
        assert(!p.operation && !p.deadline && !p.subject && !p.address && !p.bytes && !p.direction && !p.inherit);
        assert(os_native_reply_valid_v1(c,reply));
    } else {
        const Reply success={0,0}, wrong={0,1}, cancel={MERIDIAN_NATIVE_CANCELLED_V1,0},
                    denied={MERIDIAN_NATIVE_DENIED_V1,0}, bad_cancel={MERIDIAN_NATIVE_CANCELLED_V1,1};
        assert(p.operation==OP && p.deadline==end && !p.subject && !p.address && !p.bytes && !p.direction && !p.inherit);
        assert(os_native_reply_valid_v1(c,success) && !os_native_reply_valid_v1(c,wrong));
        assert(os_native_reply_valid_v1(c,cancel) && os_native_reply_valid_v1(c,denied) &&
               !os_native_reply_valid_v1(c,bad_cancel));
    }
}
int main(void) {
    const uint64_t dates[]={0,1,1000,UINT64_C(0x100000001),UINT64_MAX-1,UINT64_MAX};
    unsigned total=0;
    for (unsigned i=0;i<sizeof dates/sizeof dates[0];++i)
        for(unsigned mask=0;mask<8;++mask) {
            uint64_t d=dates[i];
            Call c=meridian_native_request_v1(OP,d,mask&1,mask&2,mask&4);
            verify(c,d,(mask || d==UINT64_MAX) ? MERIDIAN_NATIVE_INVALID_V1:0);
            ++total;
        }
#ifdef TEST_SLEEP
    printf("PASS explicit SLEEP_UNTIL finite/shape/reply cases=%u\n",total);
#else
    printf("PASS omitted SLEEP_UNTIL stays UNKNOWN cases=%u\n",total);
#endif
}
