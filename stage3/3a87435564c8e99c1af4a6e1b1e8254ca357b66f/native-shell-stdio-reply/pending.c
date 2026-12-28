/* Confirm the unchanged private WAIT/CLOSE error classifier; no live session. */
#include <assert.h>
#include <stdio.h>
#include "loop.c"
int main(void) {
    const uint64_t values[]={0,1,UINT64_C(1)<<32,UINT64_MAX};
    const unsigned terminal[]={MERIDIAN_NATIVE_HANDLE_V1,MERIDIAN_NATIVE_CHILD_V1};
    unsigned cases=0;
    for(unsigned t=0;t<2;++t) for(unsigned j=0;j<=19;++j) for(unsigned k=0;k<4;++k) {
        Reply r={j==19?UINT64_MAX:j==18?(UINT64_C(1)<<32)|terminal[t]:j,values[k]};
        uint64_t expected=0;
        if (r.status) {
            if (r.status>16 || r.value) expected=MERIDIAN_NATIVE_INVALID_V1;
            else if (r.status!=terminal[t]) expected=r.status;
        }
        assert(pending_error(r,terminal[t])==expected); ++cases;
    }
    printf("pending_classifier=%u OK\n",cases);
}
