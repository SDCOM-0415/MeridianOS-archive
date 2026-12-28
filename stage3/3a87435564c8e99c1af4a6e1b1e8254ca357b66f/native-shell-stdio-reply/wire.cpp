#include <meridian/native.h>
static_assert(MERIDIAN_NATIVE_IO_BYTES_V1==256 && MERIDIAN_NATIVE_READ_V1==7 &&
              MERIDIAN_NATIVE_WRITE_V1==8 && MERIDIAN_NATIVE_CLOSED_V1==13 &&
              MERIDIAN_NATIVE_CANCELLED_V1==12 && MERIDIAN_NATIVE_RETRY_V1==16);
extern "C" meridian_native_call_v1 cpp_call(uint32_t w, uint64_t n) {
    return meridian_native_request_v1(w?MERIDIAN_NATIVE_WRITE_V1:MERIDIAN_NATIVE_READ_V1,
                                     3,4096,n,MERIDIAN_NATIVE_FOREVER_V1);
}
