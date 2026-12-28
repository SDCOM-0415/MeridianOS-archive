#include <meridian/native_args.h>
#ifdef __cplusplus
extern "C" int cpp_start(const void *record, size_t bytes, struct meridian_start_field_v1 *out)
#else
int c_start(const void *record, size_t bytes, struct meridian_start_field_v1 *out)
#endif
{
    struct meridian_native_args_v1 args;
    return meridian_native_args_open_v1(record, bytes, &args) &&
        meridian_native_args_next_v1(&args, out);
}
