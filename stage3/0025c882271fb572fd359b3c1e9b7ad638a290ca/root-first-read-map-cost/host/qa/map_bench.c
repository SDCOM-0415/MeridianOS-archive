/* Host cost of the address-space subcalls only. No guest, broker, authority,
 * credential, disk, PTE mutation, privileged instruction or control transfer. */
#define _POSIX_C_SOURCE 200809L
#include <os/user_space.h>
#include <assert.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

typedef struct os_user_space_v1 Space;
typedef struct os_user_space_info_v1 Info;
extern bool os_user_space_installed_seal_v1(Space,const void *,const void *,uint64_t,uint32_t);
extern bool os_user_space_installed_live_v1(Space,uint64_t,uint32_t);
extern bool os_user_space_installed_output_v1(Space,uint64_t,uint32_t,const void *,uint64_t,
                                              uint32_t,uint32_t,const uint8_t *);
extern bool os_user_space_native_release_v1(Space,const void *);
_Static_assert(sizeof(Space)==16 && sizeof(Info)==40 && sizeof(struct os_user_space_result_v1)==24, "ABI");

enum { PAGE=4096, POOL=32, PRE=2, POST=3, PAIR=4, N=5, REPS=256, ROUNDS=31 };
static _Alignas(PAGE) uint64_t table[2][512];
static _Alignas(PAGE) uint8_t pages[POOL][PAGE];
static uint8_t kinds[POOL], staging[2], owners[2], reapers[2], queue;
static Space spaces[2];
static Info infos[2];
static const uint64_t tasks[2]={41,42};
static const uint32_t roles[2]={4,6};
static unsigned guard, used;
#ifdef COUNTING
static unsigned roots, branches, data_pages, parks;
static bool root_online=true, owned=true;
#endif

/* A single host thread holds all mock state. The only "physical addresses"
 * returned are aligned pointers into the local pool. The supervisor branch
 * is a valid shared top-level entry; it is never descended into or activated. */
uint64_t os_arch_user_kernel_root_v1(void) {
#ifdef COUNTING
    roots++;
    if (!root_online) return 0;
#endif
    return (uintptr_t)table[0];
}
uint64_t os_user_frame_alloc_v1(bool is_table) {
    for (unsigned i=0;i<POOL;i++) {
        if (kinds[i]) continue;
        kinds[i]=is_table?1:2;
        used++;
        memset(pages[i],0,PAGE);
        return (uintptr_t)pages[i];
    }
    return 0;
}
bool os_user_frame_owned_v1(uint64_t address,bool is_table) {
#ifdef COUNTING
    if (is_table) branches++; else data_pages++;
    if (!owned) return false;
#endif
    const uint64_t offset=address-(uintptr_t)pages;
    return offset<sizeof pages && offset%PAGE==0 && kinds[offset/PAGE]==(is_table?1:2);
}
bool os_user_frame_free_v1(uint64_t address,bool is_table) {
    if (!os_user_frame_owned_v1(address,is_table)) return false;
    const size_t i=(address-(uintptr_t)pages)/PAGE;
    memset(pages[i],0,PAGE);
    kinds[i]=0;
    used--;
    return true;
}
bool os_preempt_disable_v1(void) { guard++; return true; }
bool os_preempt_enable_v1(void) { assert(guard); guard--; return true; }
bool os_thread_can_park_v1(void) { return guard==1; }
bool os_scheduler_installed_reserved_v1(uint64_t task,Space h,uint32_t role) {
    for (unsigned i=0;i<2;i++)
        if (tasks[i]==task && h.owner==&owners[i] && h.token==spaces[i].token && role==roles[i]) return true;
    return false;
}
bool os_scheduler_installed_parked_v1(uint64_t task,Space h,const void *q) {
#ifdef COUNTING
    parks++;
#endif
    return task==tasks[1] && h.owner==&owners[1] && h.token==spaces[1].token && q==&queue;
}
bool os_scheduler_native_current_v1(uint64_t task,Space h) { (void)task; (void)h; abort(); }
bool os_scheduler_native_detached_v1(uint64_t task) { return task==tasks[0] || task==tasks[1]; }
_Noreturn void os_panic(const char *s) { (void)s; abort(); }

static void prepare(unsigned i,const char *file) {
    uint8_t image[65536];
    FILE *f=fopen(file,"rb"); assert(f);
    const size_t n=fread(image,1,sizeof image,f);
    assert(n>0 && feof(f) && !ferror(f)); assert(fclose(f)==0);
    struct os_user_space_result_v1 c=os_user_space_create_v1(&staging[i],image,n);
    assert(c.status==0 && c.space.token && c.space.owner==&staging[i]);
    Info inf=infos[i]=os_user_space_query_v1(c.space);
    assert(inf.root && inf.loads==2 && inf.table_pages==5 && inf.stack_pages==4 && inf.image_pages==3-i);
    spaces[i]=(Space){&owners[i],c.space.token};
    assert(os_user_space_installed_seal_v1(c.space,&owners[i],&reapers[i],tasks[i],roles[i]));
    printf("role=%u loads=%u table=%u image=%u stack=%u\n",
           roles[i],inf.loads,inf.table_pages,inf.image_pages,inf.stack_pages);
}
static inline bool live(unsigned i) {
    return os_user_space_installed_live_v1(spaces[i],tasks[i],roles[i]);
}
static inline bool preflight(void) {
    return os_user_space_installed_output_v1(spaces[1],tasks[1],roles[1],&queue,
                                             infos[1].stack_top-256,184,0,NULL);
}
/* One resident live(0) expansion: parent, initial/slots/final current,
 * mapped worker, job current, job worker. No reuse of a previous result. */
static inline bool seven(void) {
    return live(0) && live(0) && live(0) && live(0) && live(1) && live(0) && live(1);
}
static inline bool before(void) { return preflight() && seven(); }
static inline bool after(void) { return seven() && seven() && live(1); }
static __attribute__((noinline)) bool run(unsigned mode) {
    switch(mode) {
    case 0: case 1: return live(mode);
    case PRE: return before();
    case POST: return after();
    case PAIR: return before() && after();
    default: abort();
    }
}
static const char *const names[N]={"init","mountd","pre","post","pair"};
#ifdef COUNTING
static void count(void) {
    const unsigned init[N]={1,0,5,10,15},worker[N]={0,1,3,5,8};
    for (unsigned i=0;i<N;i++) {
        roots=branches=data_pages=parks=0;
        assert(run(i));
        assert(roots==init[i]+worker[i] && branches==5*roots &&
               data_pages==7*init[i]+6*worker[i] && parks==(i==PRE || i==PAIR));
        printf("%s roots=%u table_owned=%u data_owned=%u output_preflights=%u\n",
               names[i],roots,branches,data_pages,parks);
    }
    assert(!os_user_space_installed_live_v1(spaces[0],tasks[0],roles[1]));
    assert(!os_user_space_installed_live_v1(spaces[1],tasks[0],roles[1]));
    root_online=false; assert(!live(0) && !preflight()); root_online=true;
    owned=false; assert(!live(1) && !preflight()); owned=true;
    assert(run(PAIR));
    puts("controls=role/task/root-unavailable/ownership-unavailable rejected; restored=ok");
}
#else
static uint64_t ns(clockid_t clk) {
    struct timespec ts;
    assert(clock_gettime(clk,&ts)==0);
    return (uint64_t)ts.tv_sec*1000000000ull+ts.tv_nsec;
}
static int cmp(const void *a,const void *b) {
    const uint64_t x=*(const uint64_t *)a,y=*(const uint64_t *)b;
    return (x>y)-(x<y);
}
static void timing(void) {
    uint64_t cpu[N][ROUNDS],wall[N][ROUNDS];
    for (unsigned j=0;j<REPS;j++) assert(run(PAIR));
    printf("warmup=%d pairs, rounds=%d, reps=%d, units=ns/group of calls\n",REPS,ROUNDS,REPS);
    for (unsigned r=0;r<ROUNDS;r++) {
        for (unsigned k=0;k<N;k++) {
            const unsigned m=(k+r)%N;
            const uint64_t start=ns(CLOCK_MONOTONIC),t=ns(CLOCK_THREAD_CPUTIME_ID);
            for (unsigned j=0;j<REPS;j++) assert(run(m));
            cpu[m][r]=ns(CLOCK_THREAD_CPUTIME_ID)-t;
            wall[m][r]=ns(CLOCK_MONOTONIC)-start;
        }
        printf("round %02u cpu/wall",r);
        for (unsigned m=0;m<N;m++) printf(" %s=%"PRIu64"/%"PRIu64,names[m],cpu[m][r]/REPS,wall[m][r]/REPS);
        putchar('\n');
    }
    for (unsigned i=0;i<N;i++) {
        qsort(cpu[i],ROUNDS,sizeof(uint64_t),cmp);
        qsort(wall[i],ROUNDS,sizeof(uint64_t),cmp);
        printf("%s cpu-p10/p50/p90=%"PRIu64"/%"PRIu64"/%"PRIu64" wall-p50/p90=%"PRIu64"/%"PRIu64"\n",
               names[i],cpu[i][3]/REPS,cpu[i][15]/REPS,cpu[i][27]/REPS,wall[i][15]/REPS,wall[i][27]/REPS);
    }
}
#endif
int main(int argc,char **argv) {
    assert(argc==3);
    table[0][0]=(uintptr_t)table[1] | 3;
    assert(os_preempt_disable_v1());
    prepare(0,argv[1]); prepare(1,argv[2]);
    assert(used==23 && infos[0].root!=infos[1].root && spaces[0].token!=spaces[1].token);
#ifdef COUNTING
    count();
#else
    timing();
#endif
    for(unsigned i=0;i<2;i++) assert(os_user_space_native_release_v1(spaces[i],&reapers[i]));
    assert(used==0 && os_preempt_enable_v1() && !guard);
    puts("released=23 remaining=0 PASS");
}
