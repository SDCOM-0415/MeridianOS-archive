// Actual scheduler and slice policy; Linux host contexts instead of HAL/IRQs.
#define _GNU_SOURCE
#include <assert.h>
#include <stdlib.h>
#include <string.h>
#include <ucontext.h>
#include <sys/mman.h>
#include "scheduler.c"
static bool irq=true, trusted=true, fail_alloc;
static struct os_kvmem_v1 staged;
static ucontext_t console_ctx;
static struct thread workers[2];
static unsigned live_stacks, finished;
extern void clock_at(uint64_t);
extern bool os_installed_verifier_poll_v1(bool);
bool os_arch_interrupts_enabled(void){return irq;}
void os_arch_interrupts_enable_v1(void){assert(!irq);irq=true;}
void os_interrupts_disable(void){assert(irq);irq=false;}
void os_arch_idle_if_unchanged(uint64_t now){(void)now;abort();}
uint64_t os_arch_user_kernel_root_v1(void){return trusted?UINT64_C(0x111000):0;}
void os_log_emergency(void){abort();}
void os_log(const char *s){(void)s;abort();}
void os_log_uint(uint64_t i){(void)i;abort();}
void os_repair_mutex_depart_locked_v1(uint64_t id){assert(!irq && id==current->id);}
void __wrap_os_process_run_v1(void){abort();}
void *os_slab_alloc_locked_v1(size_t n){assert(!irq);return calloc(1,n);}
bool os_slab_free_locked_v1(void *p){assert(!irq);free(p);return true;}
struct os_kvmem_v1 os_kstack_alloc_locked_v1(size_t pages){
    assert(!irq);
    if(fail_alloc)return (struct os_kvmem_v1){0};
    size_t size=(pages+2)*OS_PAGE_SIZE;
    char *m=mmap(NULL,size,PROT_NONE,MAP_PRIVATE|MAP_ANONYMOUS,-1,0);
    assert(m!=MAP_FAILED && !mprotect(m+OS_PAGE_SIZE,pages*OS_PAGE_SIZE,PROT_READ|PROT_WRITE));
    ucontext_t *c=calloc(1,sizeof *c); assert(c);
    ++live_stacks;
    staged=(struct os_kvmem_v1){(uintptr_t)(m+OS_PAGE_SIZE),pages,(uint64_t)(uintptr_t)c};
    return staged;
}
bool os_kstack_free_locked_v1(struct os_kvmem_v1 stack){
    assert(!irq && live_stacks>1 && !on_stack(&(struct thread){.stack=stack},(uintptr_t)&stack));
    memset((void *)stack.base,0,stack.pages*OS_PAGE_SIZE);
    assert(!munmap((void *)(stack.base-OS_PAGE_SIZE),(stack.pages+2)*OS_PAGE_SIZE));
    --live_stacks; ++finished;
    free((void *)(uintptr_t)stack.generation);return true;
}
void *os_arch_context_init(void *top){
    ucontext_t *c=(ucontext_t *)(uintptr_t)staged.generation;
    assert((uintptr_t)top==staged.base+staged.pages*OS_PAGE_SIZE);
    assert(!getcontext(c));
    c->uc_stack.ss_sp=(void *)(staged.base+64);
    c->uc_stack.ss_size=staged.pages*OS_PAGE_SIZE-64;
    c->uc_link=NULL;
    makecontext(c,os_thread_start,0);
    return c;
}
void os_arch_context_switch(void **old,void *next){
    assert(!irq);
    if(!*old)*old=&console_ctx;
    assert(!swapcontext(*old,next));
    assert(!irq);
}
unsigned host_depth(void){return current->slice.depth;}
void host_init(void){
    next_id=17;
    os_scheduler_init();
    assert(current->id==17);
    for(unsigned i=0;i<2;++i){
        struct thread *t=workers+i;
        t->id=i?32:22;t->slot=i+2;t->state=SLEEPING;t->deadline=UINT64_MAX;t->entry=process_entry;
        initial_group.slots[t->slot]=t;initial_group.occupied|=1u<<t->slot;
    }
    next_id=33;
}
void context(uint64_t t){
    assert(irq && !current->slice.depth && (current==&systems[CONSOLE] || current==workers+1));
    assert(t==17 || t==32);
    current=t==17?&systems[CONSOLE]:workers+1;
}
void host_corrupt(unsigned code){
    assert(irq && os_scheduler_service_context_v1());
    switch(code){
        case 0:trusted=true;fail_alloc=false;current->mutexes[0]=0;pending_init=NULL;break;
        case 1:trusted=false;break;
        case 2:fail_alloc=true;break;
        case 3:current->mutexes[0]=1;break;
        case 4:pending_init=&workers[0];break;
        case 5:workers[0].state=EXITED;break;
        case 6:workers[1].state=EXITED;break;
        case 7:worker_stack_pages=OS_WORKER_STACK_PAGES_V1-OS_STACK_MAX_PAGES_V1+1;break;
        case 8:next_id=0;break;
        default:abort();
    }
}
void host_join_denied(uint64_t id){
    assert(verifier==id && lookup(id));
    assert(os_thread_join_until_v1(id,0)==OS_JOIN_INVALID);
    assert(!os_scheduler_verifier_collect_v1(id));
    assert(!os_scheduler_verifier_current_v1());
    assert(os_preempt_disable_v1());
    assert(!os_scheduler_verifier_start_v1());
    assert(!os_scheduler_verifier_collect_v1(id+1));
    assert(os_preempt_enable_v1());
}
static void impostor(void *arg){
    (void)arg;
    assert(!os_scheduler_verifier_current_v1() && !os_scheduler_verifier_start_v1());
    assert(!os_installed_verifier_poll_v1(false));
}
void host_impostor(void){
    const uint64_t id=os_thread_create_cpu_v1("login-verifier",impostor,NULL,OS_PRIORITY_NORMAL);
    assert(id);os_thread_yield();assert(os_thread_join_until_v1(id,0)==OS_JOIN_RECLAIMED);
}
void host_attest(void){
    assert(current->id==verifier && verifier && os_scheduler_verifier_current_v1()==verifier);
    current->mutexes[0]=1;assert(!os_scheduler_verifier_current_v1());current->mutexes[0]=0;
    assert(os_preempt_disable_v1()); assert(!os_scheduler_verifier_current_v1());
    assert(os_preempt_enable_v1());
    trusted=false; assert(!os_scheduler_verifier_current_v1()); trusted=true;
    current->native.token=3;assert(!os_scheduler_verifier_current_v1());current->native.token=0;
    current->entry=impostor;assert(!os_scheduler_verifier_current_v1());current->entry=verifier_entry;
    current->slice.priority=0;assert(!os_scheduler_verifier_current_v1());current->slice.priority=OS_PRIORITY_NORMAL;
    const unsigned pages=current->stack.pages;
    current->stack.pages=4;assert(!os_scheduler_verifier_current_v1());current->stack.pages=pages;
    const uintptr_t base=current->stack.base;
    current->stack.base=0;assert(!os_scheduler_verifier_current_v1());current->stack.base=base;
    os_interrupts_disable();assert(!os_scheduler_verifier_current_v1()); os_arch_interrupts_enable_v1();
    assert(os_scheduler_verifier_current_v1()==verifier);
}
void host_drained(uint64_t task){
    assert(!verifier && !lookup(task) && live_stacks==1 && finished && !worker_stack_pages);
}
void exit_shell(void) {
    assert(!current->slice.depth && os_scheduler_service_context_v1());
    struct thread *t=lookup(next_id-1);
    assert(t && t->entry==process_entry && t->state==READY);
    t->state=EXITED;
}
