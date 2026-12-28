/* Separate provider unit. Only the existing maintenance table. No
 * installed catalog, request, credential, subject or successful stub. */
#include <assert.h>
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include "src/kernel/module_services.c"

static int failure;
static unsigned generations, batches, clears, rejected_logs;
static bool supervisor = true;
bool os_scheduler_service_context_v1(void) { return supervisor; }
void os_log(const char *s) {
    if (strcmp(s,"RNG v1: seeded (RDSEED, HMAC_DRBG/SHA-256)\n")) ++rejected_logs;
}
extern enum os_random_status_v1 __real_os_arch_seed_batch_v1(uint64_t *, size_t);
enum os_random_status_v1 __wrap_os_arch_seed_batch_v1(uint64_t *p, size_t n) {
    assert(supervisor && n==(batches ? 5 : 7));
    ++batches;
    if (failure) return failure;
    return __real_os_arch_seed_batch_v1(p, n);
}
extern void __real_os_drbg_clear_v1(void);
void __wrap_os_drbg_clear_v1(void) { ++clears; __real_os_drbg_clear_v1(); }
extern void __real_os_drbg_generate_v1(void *, size_t);
void __wrap_os_drbg_generate_v1(void *p, size_t n) {
    assert(n == 16 && supervisor); ++generations; __real_os_drbg_generate_v1(p,n);
}
static void clear(uint8_t *out) {
    for(unsigned i=0;i<16;i++) ((volatile uint8_t *)out)[i]=0;
}
static int clean(const uint8_t *p) {
    unsigned v=0; for(unsigned i=0;i<16;i++) v|=p[i]; return v==0;
}
int main(int argc, char **argv) {
    static const struct os_module_desc_v1 isolated[] = {
        DESC(OS_MOD_RANDOM, 0, 0, 0, random_service, random_init, random_fini, 0)
    };
    assert(argc==2);
    int mode = atoi(argv[1]); assert(mode>=0 && mode<=3);
    assert(os_modules_boot_v1(isolated,1,NULL,NULL)==0);
    if (!os_module_active_v1(OS_MOD_RANDOM)) {
        assert(rejected_logs && !generations);
        puts("provider: this host did not seed; generation/reseed NOT tested"); return 0;
    }
    struct os_module_ref_v1 ref;
    assert(os_module_acquire_v1(OS_MOD_RANDOM,1,sizeof random_service,&ref)==0);
    const struct os_random_module_v1 *rng = (const void *)ref.iface;
    assert(rng==&random_service && rng->status()==OS_RANDOM_READY && batches==1);
    uint8_t out[16] = {0};
    supervisor=false;
    assert(rng->status()==OS_RANDOM_WRONG_CONTEXT && !rng->fill(out,16) && clean(out));
    supervisor=true;
    for(unsigned i=0;i<256;i++) {
        assert(rng->fill(out,16)); clear(out);
    }
    assert(batches==1 && generations==256);
    failure=mode;
    bool ok=rng->fill(out,16);
    assert(batches==2);
    if (!ok) {
        assert(clean(out) && clears && generations==256 && rng->status()!=OS_RANDOM_READY);
        if(mode) assert(rng->status()==(unsigned)mode);
        failure=0;
        assert(!rng->fill(out,16) && clean(out) && batches==2 && generations==256);
    } else {
        clear(out); assert(!mode && generations==257);
    }
    assert(os_module_release_v1(ref.token)==0 && os_module_stop_v1(OS_MOD_RANDOM)==0 && clears);
    printf("provider-only mode=%d reseed=%s generations=%u batches=%u clears=%u\n",
           mode, ok?"accepted":"refused",generations,batches,clears);
}
