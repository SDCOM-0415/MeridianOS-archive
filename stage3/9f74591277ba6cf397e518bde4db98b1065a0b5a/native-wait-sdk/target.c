#include <meridian/native.h>
#ifdef __cplusplus
extern "C" int cpp_request(
#else
int c_request(
#endif
    struct meridian_native_reply_v1 info, struct meridian_native_reply_v1 ticks,
    uint64_t child, uint64_t span, struct meridian_native_call_v1 *out)
{
    uint64_t end;
    return meridian_native_deadline_after_ticks_v1(ticks, span, &end) &&
           meridian_native_wait_request_v1(info, child, end, out);
}
