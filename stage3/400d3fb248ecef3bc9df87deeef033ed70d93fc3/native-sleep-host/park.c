/* Real scheduler on its ordinary kernel test records; no users, addresses,
 * session provider, auth issuance, CPU privilege or guest entry involved.
 * Simulated HAL switch advances the timer and resumes the same parked worker
 * only after the production queue/expiry/wake code marks it ready. */
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include "scheduler.c"
static struct thread thread;
static uint64_t stack_base;
static const uint8_t sleep_key=13, wait_key=0, ipc_key=9;
static uint64_t now, wake_at;
static bool enabled, cancel;
static unsigned switches, tests;
uint64_t os_ticks(void) { return now; }
bool os_arch_interrupts_enabled(void) { return enabled; }
void os_arch_interrupts_enable_v1(void) { assert(!enabled); enabled=true; }
void os_interrupts_disable(void) { assert(enabled); enabled=false; }
void os_arch_idle_if_unchanged(uint64_t observed) { (void)observed; abort(); }
_Noreturn void os_panic(const char *message) { fprintf(stderr,"%s\n",message); abort(); }
void os_arch_context_switch(void **prev, void *next)
{
    assert(!enabled && prev==&thread.context && next==systems[CONSOLE].context);
    assert(current==&systems[CONSOLE] && thread.state==PARKED &&
           thread.queue==&sleep_key && thread.slice.depth==1 && !thread.mutex_wait);
    ++switches;
    enabled=true;
    now=wake_at;
    assert(!os_thread_wake_v1(thread.id,&wait_key,true));
    assert(!os_thread_wake_v1(thread.id,&ipc_key,true));
    assert(!os_thread_wake_v1(thread.id-1,&sleep_key,true)); /* completed old slot identity */
    assert(thread.state==PARKED);
    if (cancel) {
        assert(os_thread_wake_v1(thread.id,&sleep_key,true)==(now<thread.deadline));
        assert(thread.result==(now<thread.deadline?OS_PARK_CANCEL:OS_PARK_TIMEOUT));
    } else {
        os_interrupts_disable();
        assert(expire_locked(&thread,now));
        os_arch_interrupts_enable_v1();
    }
    assert(thread.state==READY && thread.queue==&sleep_key);
    os_interrupts_disable();
    current->state=READY;
    current=&thread;
    thread.state=RUNNING;
}
static void one(uint64_t start,uint64_t deadline,uint64_t resume,bool want_cancel, unsigned expected)
{
    thread=(struct thread){.id=tests+3,.slot=FIRST_WORKER,.state=RUNNING,
        .stack={.base=(uintptr_t)&stack_base},.slice={.depth=1}};
    systems[CONSOLE]=(struct thread){.id=1,.slot=CONSOLE,.state=READY,.slice={.depth=1}};
    initial_group.slots[CONSOLE]=&systems[CONSOLE];
    initial_group.slots[FIRST_WORKER]=&thread;
    initial_group.occupied=(1u<<CONSOLE)|(1u<<FIRST_WORKER);
    stack_base=sentinel;
    current=&thread;
    enabled=true; now=start; wake_at=resume; cancel=want_cancel;
    const unsigned before=switches;
    assert(os_thread_can_park_v1());
    assert(os_thread_park_v1(&sleep_key,deadline)==expected);
    assert(os_thread_can_park_v1() && current==&thread && thread.state==RUNNING &&
           !thread.queue && !thread.mutex_wait && enabled);
    assert(switches-before==(unsigned)(deadline>start));
    ++tests;
}
int main(void)
{
    for(unsigned i=0;i<128;++i) {
        uint64_t t=100+i;
        one(t,0,t,false,OS_PARK_TIMEOUT);
        one(t,t-1,t,false,OS_PARK_TIMEOUT);
        one(t,t,t,false,OS_PARK_TIMEOUT);
        one(t,t+10,t+10,false,OS_PARK_TIMEOUT);
        one(t,t+10,t+9,true,OS_PARK_CANCEL);
        one(t,t+10,t+10,true,OS_PARK_TIMEOUT);
        one(t,t+10,t+11,true,OS_PARK_TIMEOUT);
    }
    one(UINT64_MAX-2,UINT64_MAX-1,UINT64_MAX-1,false,OS_PARK_TIMEOUT);
    printf("PASS production park guard cases=%u switch_adapters=%u\n",tests,switches);
}
