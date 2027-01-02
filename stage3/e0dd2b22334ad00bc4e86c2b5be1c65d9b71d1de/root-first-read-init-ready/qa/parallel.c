/* Host-only cooperative stacks, no thread or hardware scheduling. */
#define _XOPEN_SOURCE 700
#include <ucontext.h>
#include <stdint.h>
#include <stdlib.h>

#if !defined(__linux__) || !defined(__x86_64__) || !defined(QA_EXCHANGE)
#error Linux x86_64 exchange fixture only
#endif
extern uint32_t qa_worker(void);
static ucontext_t parent, child;
static _Alignas(16) unsigned char stack[1024 * 1024];
static int started;
static uint32_t result = UINT32_MAX;

static void child_entry(void)
{
    result = qa_worker();
}

uint32_t qa_resume(void)
{
    if (result != UINT32_MAX) abort();
    if (!started) {
        if (getcontext(&child) != 0) abort();
        child.uc_stack.ss_sp = stack;
        child.uc_stack.ss_size = sizeof stack;
        child.uc_stack.ss_flags = 0;
        child.uc_link = &parent;
        makecontext(&child, child_entry, 0);
        started = 1;
    }
    if (swapcontext(&parent, &child) != 0) abort();
    return result;
}

void qa_pause(void)
{
    if (!started || result != UINT32_MAX || swapcontext(&child, &parent) != 0) abort();
}

