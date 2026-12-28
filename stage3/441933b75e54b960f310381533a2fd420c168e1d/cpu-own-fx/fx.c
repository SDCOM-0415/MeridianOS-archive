/* Positive own-state checks using production stack init/switch only.
 * Host adapter imposes ordinary MS x64 call ABI, not firmware IRQ state. */
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

typedef struct { _Alignas(16) uint8_t b[512]; } Fp;
extern __attribute__((ms_abi)) uintptr_t os_arch_context_init(uintptr_t);
extern __attribute__((ms_abi)) void os_arch_context_switch(uintptr_t *, uintptr_t);
extern void probe_fp_load(const Fp *, unsigned);
extern void probe_fp_save(Fp *);
extern void probe_fp_restore(const Fp *);
static _Alignas(16) uint8_t stack[32768];
static uintptr_t root_sp, thread_sp;
static Fp pattern, expected, actual, saved;
static unsigned initial_checked, own_checked, exchanges, selected;

_Noreturn void os_panic(const char *message) { (void)message; abort(); }
uint64_t os_ticks(void) { abort(); }

static void set_pattern(unsigned salt)
{
    for (unsigned i=0;i<256;++i) pattern.b[i]=(uint8_t)(i*17u+salt);
}

static unsigned word(const Fp *p, unsigned off)
{
    return p->b[off] | (unsigned)p->b[off+1]<<8;
}

static void fresh(void)
{
    probe_fp_save(&actual);
    assert(word(&actual,0)==0x037f && word(&actual,2)==0 && actual.b[4]==0);
    assert(word(&actual,24)==0x1f80 && word(&actual,26)==0);
    for(unsigned slot=0;slot<8;++slot)
        for (unsigned i=0;i<10;++i) assert(!actual.b[32+slot*16+i]);
    for(unsigned i=160;i<416;++i) assert(!actual.b[i]);
    ++initial_checked;
}

static void same(void)
{
    probe_fp_save(&actual);
    assert(word(&expected,0)==word(&actual,0) && word(&expected,2)==word(&actual,2));
    assert(expected.b[4]==actual.b[4] && word(&expected,24)==word(&actual,24));
    for(unsigned slot=0;slot<8;++slot)
        for (unsigned i=0;i<10;++i)
            assert(expected.b[32+slot*16+i]==actual.b[32+slot*16+i]);
    for(unsigned i=160;i<416;++i) assert(expected.b[i]==actual.b[i]);
    ++own_checked;
}

_Noreturn __attribute__((ms_abi)) void os_thread_start(void)
{
    fresh();
    for(unsigned j=0;j<31;++j) {
        set_pattern(j*3+selected);
        probe_fp_load(&pattern,(selected+j)%4);
        probe_fp_save(&expected);
        assert(word(&expected,0)==(0x037f|(((selected+j)%4)<<10)));
        assert(word(&expected,24)==(0x1f80|(((selected+j)%4)<<13)) && expected.b[4]==0xff);
        for(unsigned i=160;i<416;++i) assert(expected.b[i]==pattern.b[i-160]);
        os_arch_context_switch(&thread_sp,root_sp);
        same();
    }
    os_arch_context_switch(&thread_sp,root_sp);
    abort();
}

int main(void)
{
    probe_fp_save(&saved);
    for(selected=0;selected<32;++selected) {
        thread_sp=os_arch_context_init((uintptr_t)stack+sizeof stack);
        assert(thread_sp==(uintptr_t)(stack+sizeof stack)-592 && thread_sp%16==0);
        for(unsigned j=0;j<32;++j) {
            os_arch_context_switch(&root_sp,thread_sp);
            ++exchanges;
        }
    }
    probe_fp_restore(&saved);
    assert(initial_checked==32 && own_checked==992 && exchanges==1024);
    printf("PASS actual context init/switch fresh=%u own_resume=%u host_switch_roundtrips=%u\n",
           initial_checked,own_checked,exchanges);
}
