/* Only the pure D-028 codec. 4096 is a wire value, never dereferenced. */
#include <os/native_abi.h>
#include <assert.h>
#include <stdio.h>
#include <string.h>
typedef struct meridian_native_call_v1 Call;
typedef struct meridian_native_reply_v1 Reply;
extern Call cpp_call(uint32_t,uint64_t),rs_call(uint32_t,uint64_t);
static unsigned checks, accepted, invalid_lengths;
static void test(Call req, uint64_t s, uint64_t n, int ok) {
    assert(os_native_reply_valid_v1(req,(Reply){s,n})==ok);
    ++checks; accepted+=ok;
}
int main(void) {
    for (unsigned w=0;w<=1;++w) {
        for (unsigned n=0;n<=257;++n) {
            Call c=meridian_native_request_v1(w?MERIDIAN_NATIVE_WRITE_V1:MERIDIAN_NATIVE_READ_V1,
                                              3,4096,n,MERIDIAN_NATIVE_FOREVER_V1);
            Call cpp=cpp_call(w,n),rs=rs_call(w,n);
            assert(!memcmp(&c,&cpp,sizeof c) && !memcmp(&c,&rs,sizeof c));
            struct os_native_plan_v1 p=os_native_decode_v1(c);
            if (!n || n>256) { assert(p.status==MERIDIAN_NATIVE_INVALID_V1); ++invalid_lengths; continue; }
            assert(!p.status && p.operation==7+w && p.bytes==n && p.deadline==UINT64_MAX);
            for (unsigned v=0;v<=257;++v) test(c,0,v,v<=n&&(!w||v));
            test(c,0,UINT64_C(1)<<32,0);
            test(c,0,UINT64_MAX,0);
            for (unsigned i=1;i<=19;++i) {
                uint64_t s=i==19?UINT64_MAX:i==18?(UINT64_C(1)<<32)|13:i;
                test(c,s,0,s<=16);
                test(c,s,1,0); test(c,s,UINT64_C(1)<<32,0); test(c,s,UINT64_MAX,0);
            }
        }
    }
    assert(checks==172032 && invalid_lengths==4);
    printf("sdk_call_parity=516 invalid_requests=%u reply_shapes=%u accepted=%u OK\n",
           invalid_lengths,checks,accepted);
}
