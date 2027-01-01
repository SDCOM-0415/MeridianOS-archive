#define _XOPEN_SOURCE 700
#include <ucontext.h>
#include <stdio.h>
#include <stdlib.h>
#include <assert.h>
#include <os/scheduler.h>
#include <os/kvmem.h>
#include <os/memory.h>
#include <os/interrupts.h>
#include <os/log.h>
#include "slab.h"
#include "sched_policy.h"
// Host HAL: plain contexts, manual clock, no installed process, no disk.
static ucontext_t ctx[4]; static unsigned nc;
static bool irq=true;
static uint64_t ticks;
static int switches;
extern _Noreturn void os_thread_start(void);
extern void qa_queue(bool,uint64_t,uint64_t);
extern void qa_clock(uint64_t);
extern void qa_turn(void);
extern void qa_other(void);
extern uint32_t qa_first(uint64_t);
extern void qa_mock_bind_end(uint64_t);
void os_log(const char *s){fputs(s,stderr);}
void os_log_emergency(void){}
void os_log_uint(uint64_t n){fprintf(stderr,"%llu",(unsigned long long)n);}
void os_log_char(char c){fputc(c,stderr);}
_Noreturn void os_panic(const char *s){fprintf(stderr,"%s\n",s);abort();}
bool os_arch_interrupts_enabled(void){return irq;}
void os_interrupts_disable(void){assert(irq); irq=false;}
void os_arch_interrupts_enable_v1(void){assert(!irq); irq=true;}
void os_arch_idle_if_unchanged(uint64_t now){(void)now; abort();}
uint64_t os_ticks(void){return ticks;}
void *os_slab_alloc_locked_v1(size_t n){assert(!irq);return calloc(1,n);}
bool os_slab_free_locked_v1(void *p){free(p);return true;}
void os_repair_mutex_depart_locked_v1(uint64_t id){(void)id;abort();}
struct os_kvmem_v1 os_kstack_alloc_locked_v1(size_t n){
    assert(!irq && n==OS_STACK_MIN_PAGES_V1);
    void *p=aligned_alloc(OS_PAGE_SIZE,n*OS_PAGE_SIZE);
    assert(p); return (struct os_kvmem_v1){(uintptr_t)p,n,1};
}
bool os_kstack_free_locked_v1(struct os_kvmem_v1 s){free((void*)s.base);return true;}
void *os_arch_context_init(void *end){
    assert(!irq && ++nc<4);
    ucontext_t *p=&ctx[nc]; assert(!getcontext(p));
    const size_t len=OS_STACK_MIN_PAGES_V1*OS_PAGE_SIZE-64;
    p->uc_stack.ss_sp=(char*)end-len; p->uc_stack.ss_size=len;
    p->uc_stack.ss_flags=0; p->uc_link=NULL; makecontext(p,os_thread_start,0); return p;
}
void os_arch_context_switch(void **old,void *next){
    assert(!irq && next);
    if (!*old) *old=&ctx[0];
    ++switches;
    assert(!swapcontext(*old,next)); assert(!irq);
}
static void inject(unsigned n){
    for(unsigned k=0;k<n;k++){
        os_interrupts_disable(); ++ticks; os_scheduler_tick_v1(); os_arch_interrupts_enable_v1();
    }
}
enum kind {NONE,INIT_RECV,BIND,STOP_POLL,READ};
struct slot {unsigned seq; enum kind kind; os_thread_id id;};
static struct slot slots[2];
static unsigned serial, init_ticks, mount_ticks, older_cost, later_cost;
static uint64_t read_start, read_park;
static void submit(unsigned n, enum kind kind){
    assert(os_preempt_disable_v1());
    struct slot *p=&slots[n]; assert(!p->seq);
    *p=(struct slot){++serial,kind,os_thread_current_v1()};
    if(kind==READ||kind==BIND){
        if (kind==READ) read_park=os_ticks();
        qa_queue(kind==BIND,os_ticks(),kind==READ?read_start+100:os_ticks()+100);
    }
    assert(os_thread_park_v1(p,UINT64_MAX)==OS_PARK_WAKE);
    assert(os_preempt_enable_v1());
}
static void init_worker(void *unused){
    (void)unused;
    inject(init_ticks);
    submit(0,INIT_RECV);
    abort();
}
static void mount_worker(void *unused){
    (void)unused;
    qa_clock(os_ticks()); submit(1,BIND); qa_clock(os_ticks());
    submit(1,STOP_POLL);
    read_start=os_ticks(); qa_clock(read_start);
    inject(mount_ticks);
    submit(1,READ); abort();
}
int main(int argc,char **argv){
    assert(argc==5);
    init_ticks=atoi(argv[1]);mount_ticks=atoi(argv[2]);
    older_cost=atoi(argv[3]);later_cost=atoi(argv[4]);
    os_scheduler_init();
    os_thread_id init=os_thread_create_cpu_v1("first",init_worker,NULL,OS_PRIORITY_NORMAL);
    os_thread_id mnt=os_thread_create_cpu_v1("second",mount_worker,NULL,OS_PRIORITY_NORMAL);
    assert(init && mnt && init!=mnt);
    char sequence[32]={0}; unsigned prior=0; int read_self=0;
    for(unsigned pass=0;pass<sizeof(sequence)-1;pass++){
        int was=switches; os_thread_yield();
        assert(os_scheduler_service_context_v1()); qa_turn();
        if (switches==was && slots[1].kind==READ) ++read_self;
        struct slot *x=slots[0].seq && (!slots[1].seq||slots[0].seq<slots[1].seq) ?
                     &slots[0]:&slots[1];
        if(!x->seq){sequence[pass]='-';continue;}
        sequence[pass]="-IBSR"[x->kind];
        if(x->kind==INIT_RECV){
            qa_other();
            // A modeled empty ticket no longer competes for FIFO; the worker stays parked.
            if(slots[1].kind==READ){prior++; inject(older_cost);}
            x->seq=0;continue;
        }
        if(x->kind==READ){
            inject(later_cost);
            uint32_t obs=qa_first(os_ticks());
            struct os_thread_runtime_v1 ir,mr;
            assert(os_thread_runtime_v1(init,&ir) && os_thread_runtime_v1(mnt,&mr));
            printf("%u %u %u %u %s %u %d %u %llu %llu %llu %llu\n",
                init_ticks,mount_ticks,older_cost,later_cost,sequence,prior,read_self,obs,
                (unsigned long long)ir.preemptions,(unsigned long long)mr.preemptions,
                (unsigned long long)(os_ticks()-read_start),(unsigned long long)(os_ticks()-read_park));
            return 0;
        }
        if(x->kind==BIND){(void)qa_first(os_ticks()); qa_mock_bind_end(os_ticks());}
        assert(os_preempt_disable_v1()); assert(os_thread_wake_v1(x->id,x,false));
        x->seq=0; assert(os_preempt_enable_v1());
    }
    abort();
}
