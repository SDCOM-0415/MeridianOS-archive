#include <os/module.h>

#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/wait.h>
#include <unistd.h>

static const struct {
    struct os_module_iface_v1 header;
    int signature;
} iface = {{2, sizeof iface}, 0x1234};

struct target {
    unsigned id, need, held, inits, finalizers;
    int fail, trace;
};
static unsigned resource_left = 64;
static int journal[128];
static unsigned journal_used;
static struct {unsigned id; int status;} reports[64];
static unsigned report_count;

static void event(int n) { assert(journal_used < 128); journal[journal_used++] = n; }
static bool init(void *ctx, const struct os_module_iface_v1 *const *dependencies, size_t count) {
    struct target *t = ctx;
    assert(t->held == 0);
    ++t->inits;
    if (t->trace) event((int)t->id);
    for (size_t i = 0; i < count; ++i) assert(dependencies[i] == &iface.header);
    /* A poorly behaved nested request must never deadlock or debit state. */
    assert(os_module_start_v1(t->id) == OS_MODULE_BUSY);
    assert(os_module_stop_v1(t->id) == OS_MODULE_BUSY);
    assert(!os_module_active_v1(t->id));
    while (t->held < t->need) {
        if (!resource_left) return false;
        --resource_left;
        ++t->held;
    }
    return !t->fail;
}
static void fini(void *ctx) {
    struct target *t = ctx;
    ++t->finalizers;
    resource_left += t->held;
    t->held = 0;
    if (t->trace) event(-(int)t->id);
}
static void report(uint32_t id, int status, void *ctx) {
    assert(ctx == &report_count && report_count < 64);
    reports[report_count].id = id;
    reports[report_count++].status = status;
    struct os_module_ref_v1 r;
    assert(os_module_acquire_v1(id, 2, sizeof iface, &r) == OS_MODULE_BUSY);
}

static struct os_module_desc_v1 descriptor(struct target *t, uint32_t flags,
                                            const struct os_module_dep_v1 *deps, size_t count) {
    return (struct os_module_desc_v1){
        OS_MODULE_ABI_V1, sizeof(struct os_module_desc_v1), t->id, flags,
        deps, count, &iface.header, init, fini, t,
    };
}
#define DEP(n) {n, 2, sizeof iface}
#define SYS(ds) os_modules_boot_v1(ds, sizeof(ds) / sizeof((ds)[0]), report, &report_count)
#define EVENTS(...) do { \
    const int expected[] = {__VA_ARGS__}; \
    assert(journal_used == sizeof expected / sizeof expected[0]); \
    assert(!memcmp(journal, expected, sizeof expected)); \
} while (0)

static void graph_order_and_refs(void) {
    struct target a={.id=1,.need=1,.trace=1}, b={.id=2,.trace=1}, c={.id=3,.trace=1};
    struct os_module_dep_v1 a_deps[] = {DEP(2), DEP(3)}, b_deps[] = {DEP(3)};
    struct os_module_desc_v1 ds[] = {
        descriptor(&a,0,a_deps,2), descriptor(&b,0,b_deps,1), descriptor(&c,0,NULL,0),
    };
    assert(SYS(ds) == OS_MODULE_OK);
    EVENTS(3,2,1);
    assert(resource_left==63 && !report_count);
    assert(os_module_active_v1(1) && os_module_active_v1(2) && os_module_active_v1(3));
    assert(os_module_start_v1(1) == OS_MODULE_ALREADY_ACTIVE);
    assert(os_module_stop_v1(3) == OS_MODULE_BUSY);
    assert(os_module_stop_v1(2) == OS_MODULE_BUSY);
    assert(os_module_start_v1(4) == OS_MODULE_MISSING);
    assert(os_module_stop_v1(4) == OS_MODULE_MISSING);

    struct os_module_ref_v1 r={.iface=NULL,.token=900};
    assert(os_module_acquire_v1(1,1,sizeof iface,&r) == OS_MODULE_VERSION);
    assert(os_module_acquire_v1(1,2,sizeof iface+1,&r) == OS_MODULE_VERSION);
    assert(os_module_acquire_v1(1,2,0,&r) == OS_MODULE_VERSION);
    assert(r.iface==NULL && r.token==900);
    assert(os_module_acquire_v1(1,2,sizeof iface,NULL) == OS_MODULE_INVALID);
    assert(os_module_acquire_v1(1,2,sizeof iface,&r) == OS_MODULE_OK);
    const uint64_t stale = r.token;
    assert(r.iface==&iface.header && stale);
    assert(os_module_stop_v1(1) == OS_MODULE_BUSY);
    assert(os_module_release_v1(0) == OS_MODULE_INVALID);
    assert(os_module_release_v1(stale) == OS_MODULE_OK);
    assert(os_module_release_v1(stale) == OS_MODULE_INVALID);
    assert(os_module_acquire_v1(1,2,sizeof iface,&r) == OS_MODULE_OK && r.token!=stale);
    assert(os_module_release_v1(stale) == OS_MODULE_INVALID);
    assert(os_module_stop_v1(1) == OS_MODULE_BUSY);
    assert(os_module_release_v1(r.token) == OS_MODULE_OK);

    assert(os_module_stop_v1(1)==OS_MODULE_OK);
    assert(os_module_stop_v1(1)==OS_MODULE_NOT_ACTIVE);
    assert(os_module_acquire_v1(1,2,sizeof iface,&r)==OS_MODULE_NOT_ACTIVE);
    assert(os_module_stop_v1(2)==OS_MODULE_OK);
    assert(os_module_stop_v1(3)==OS_MODULE_OK && resource_left==64);
    assert(os_module_start_v1(1)==OS_MODULE_OK);
    EVENTS(3,2,1,-1,-2,-3,3,2,1);
    assert(SYS(ds) == OS_MODULE_ALREADY_ACTIVE);
}

static void optional_graph_failures(void) {
    struct target tty={.id=1,.trace=1}, missing={.id=2,.trace=1}, cycle_a={.id=3,.trace=1},
        cycle_b={.id=4,.trace=1}, bad_version={.id=5,.trace=1}, good={.id=6,.trace=1},
        bad_size={.id=7,.trace=1};
    struct os_module_dep_v1 absent[]={DEP(99)}, cyclic_a[]={DEP(4)}, cyclic_b[]={DEP(3)},
        wrong_version[]={{1,3,sizeof iface}}, wrong_size[]={{1,2,sizeof iface+1}};
    struct os_module_desc_v1 ds[] = {
        descriptor(&missing,0,absent,1),
        descriptor(&cycle_a,0,cyclic_a,1),
        descriptor(&cycle_b,0,cyclic_b,1),
        descriptor(&bad_version,0,wrong_version,1),
        descriptor(&good,0,NULL,0),
        descriptor(&tty,OS_MODULE_REQUIRED,NULL,0),
        descriptor(&bad_size,0,wrong_size,1),
    };
    assert(SYS(ds)==OS_MODULE_OK);
    assert(report_count==5);
    assert(reports[0].id==2 && reports[0].status==OS_MODULE_MISSING);
    assert(reports[1].id==3 && reports[1].status==OS_MODULE_CYCLE);
    assert(reports[2].id==4 && reports[2].status==OS_MODULE_CYCLE);
    assert(reports[3].id==5 && reports[3].status==OS_MODULE_VERSION);
    assert(reports[4].id==7 && reports[4].status==OS_MODULE_VERSION);
    EVENTS(1,6);
    assert(os_module_stop_v1(1)==OS_MODULE_PINNED_ERROR);
    assert(os_module_start_v1(2)==OS_MODULE_MISSING);
    assert(os_module_start_v1(3)==OS_MODULE_CYCLE);
    assert(os_module_start_v1(5)==OS_MODULE_VERSION);
    assert(os_module_start_v1(7)==OS_MODULE_VERSION);
    assert(os_module_active_v1(1) && os_module_active_v1(6));
    assert(!os_module_active_v1(2) && !os_module_active_v1(3) && !os_module_active_v1(4));
    assert(!os_module_active_v1(5) && !os_module_active_v1(7));
}

static void required_resource_failure(void) {
    resource_left=4;
    struct target tty={.id=1,.need=1,.trace=1}, fail={.id=2,.need=2,.trace=1},
        dep1={.id=3,.need=1,.trace=1}, dep2={.id=4,.need=1,.trace=1},
        optional={.id=5,.trace=1};
    const struct os_module_dep_v1 fail_deps[]={DEP(3),DEP(4)};
    const struct os_module_dep_v1 dep2_deps[]={DEP(3)};
    struct os_module_desc_v1 ds[] = {
        descriptor(&tty,OS_MODULE_REQUIRED,NULL,0),
        descriptor(&fail,OS_MODULE_REQUIRED,fail_deps,2),
        descriptor(&dep2,0,dep2_deps,1),
        descriptor(&dep1,OS_MODULE_PINNED,NULL,0),
        descriptor(&optional,0,NULL,0),
    };
    assert(SYS(ds)==OS_MODULE_INIT_FAILED);
    EVENTS(1,3,4,2,-2,-4,-3,-1);
    assert(resource_left==4 && fail.inits==1 && fail.finalizers==1 && !optional.inits);
    assert(report_count==1 && reports[0].id==2 && reports[0].status==OS_MODULE_INIT_FAILED);
    for (unsigned i=1;i<=5;++i) assert(!os_module_active_v1(i));
    assert(os_module_start_v1(1)==OS_MODULE_NOT_ACTIVE);
    assert(os_module_stop_v1(1)==OS_MODULE_NOT_ACTIVE);
    assert(SYS(ds)==OS_MODULE_ALREADY_ACTIVE);
}

static void required_missing(void) {
    struct target tty={.id=1,.need=1,.trace=1}, must={.id=2,.need=1,.trace=1},
        optional={.id=3,.trace=1};
    const struct os_module_dep_v1 deps[]={DEP(8)};
    const struct os_module_desc_v1 ds[] = {
        descriptor(&tty,OS_MODULE_REQUIRED,NULL,0),
        descriptor(&must,OS_MODULE_REQUIRED,deps,1),
        descriptor(&optional,0,NULL,0),
    };
    assert(SYS(ds)==OS_MODULE_MISSING);
    EVENTS(1,-1);
    assert(!must.inits && !optional.inits && resource_left==64);
    assert(!os_module_active_v1(1));
}

static void optional_partial_resource_failure(void) {
    struct target tty={.id=1,.need=1,.trace=1}, failing={.id=2,.need=1,.trace=1,.fail=1},
        sibling={.id=3,.trace=1}, dep={.id=4,.need=1,.trace=1},
        requiring={.id=5,.trace=1};
    const struct os_module_dep_v1 deps[]={DEP(4)}, dependent[]={DEP(2)};
    const struct os_module_desc_v1 ds[] = {
        descriptor(&tty,OS_MODULE_REQUIRED,NULL,0),
        descriptor(&failing,0,deps,1),
        descriptor(&sibling,OS_MODULE_PINNED,NULL,0),
        descriptor(&dep,0,NULL,0),
        descriptor(&requiring,0,dependent,1),
    };
    assert(SYS(ds)==OS_MODULE_OK);
    EVENTS(1,4,2,-2,-4,3,4);
    assert(failing.inits==1 && !requiring.inits && resource_left==62);
    assert(!os_module_active_v1(2) && os_module_active_v1(1) && os_module_active_v1(3));
    assert(os_module_stop_v1(3)==OS_MODULE_PINNED_ERROR);
    assert(os_module_stop_v1(4)==OS_MODULE_OK);
    failing.fail=0;
    assert(os_module_start_v1(5)==OS_MODULE_OK);
    assert(os_module_stop_v1(2)==OS_MODULE_BUSY);
    assert(os_module_stop_v1(5)==OS_MODULE_OK);
    assert(os_module_stop_v1(2)==OS_MODULE_OK);
    assert(os_module_stop_v1(4)==OS_MODULE_OK && resource_left==63);
}

static void malformed_catalog(void) {
    struct target t={.id=26,.trace=1};
    struct os_module_desc_v1 ds[2]={descriptor(&t,0,NULL,0),descriptor(&t,0,NULL,0)};
    assert(SYS(ds)==OS_MODULE_DUPLICATE);
    assert(report_count==1 && reports[0].id==26 && reports[0].status==OS_MODULE_DUPLICATE);
    assert(!t.inits && !t.finalizers && !journal_used);
    ds[1].id=27;
    ds[0].size=0;assert(SYS(ds)==OS_MODULE_VERSION);ds[0].size=sizeof ds[0];
    ds[0].version=2;assert(SYS(ds)==OS_MODULE_VERSION);ds[0].version=OS_MODULE_ABI_V1;
    ds[0].flags=256;assert(SYS(ds)==OS_MODULE_INVALID);ds[0].flags=0;
    ds[0].iface=NULL;assert(SYS(ds)==OS_MODULE_INVALID);ds[0].iface=&iface.header;
    const struct os_module_dep_v1 deps[]={DEP(27),DEP(27)};
    ds[0].deps=deps;ds[0].dep_count=2;assert(SYS(ds)==OS_MODULE_INVALID);
    ds[0].dep_count=OS_MODULE_MAX_DEPS+1;assert(SYS(ds)==OS_MODULE_CAPACITY);
    ds[0].dep_count=0;
    ds[0].fini=NULL;assert(SYS(ds)==OS_MODULE_INVALID);ds[0].fini=fini;
    assert(os_modules_boot_v1(NULL,1,report,&report_count)==OS_MODULE_INVALID);
    assert(os_modules_boot_v1(NULL,OS_MODULE_MAX+1,report,&report_count)==OS_MODULE_CAPACITY);
    assert(os_module_start_v1(26)==OS_MODULE_NOT_ACTIVE && !t.inits);
    assert(os_modules_boot_v1(NULL,0,report,&report_count)==OS_MODULE_OK);
    assert(!journal_used);
    assert(os_module_start_v1(26)==OS_MODULE_MISSING);
}

static void reference_capacity(void) {
    struct os_module_desc_v1 ds[OS_MODULE_MAX];
    struct target targets[OS_MODULE_MAX] = {0};
    struct os_module_dep_v1 deps[OS_MODULE_MAX] = {0};
    for (unsigned i=0;i<OS_MODULE_MAX;++i) {
        targets[i].id=i+1;targets[i].trace=1;
        deps[i]=(struct os_module_dep_v1){i+2, 2, sizeof iface};
        ds[i]=descriptor(&targets[i],0,&deps[i],i+1==OS_MODULE_MAX?0:1);
    }
    assert(SYS(ds)==OS_MODULE_OK);
    assert(journal_used==OS_MODULE_MAX);
    for(unsigned i=0;i<OS_MODULE_MAX;++i)
        assert(journal[i]==(int)(OS_MODULE_MAX-i));
    struct os_module_ref_v1 refs[OS_MODULE_MAX_REFS];
    for(unsigned i=0;i<OS_MODULE_MAX_REFS;++i)
        assert(os_module_acquire_v1(1,2,sizeof iface,&refs[i])==OS_MODULE_OK);
    struct os_module_ref_v1 extra;
    assert(os_module_acquire_v1(1,2,sizeof iface,&extra)==OS_MODULE_CAPACITY);
    assert(os_module_stop_v1(1)==OS_MODULE_BUSY);
    const uint64_t stale=refs[0].token;
    assert(os_module_release_v1(stale)==OS_MODULE_OK);
    assert(os_module_acquire_v1(1,2,sizeof iface,&extra)==OS_MODULE_OK && extra.token!=stale);
    assert(os_module_release_v1(stale)==OS_MODULE_INVALID);
    for(unsigned i=1;i<OS_MODULE_MAX_REFS;++i)
        assert(os_module_release_v1(refs[i].token)==OS_MODULE_OK);
    assert(os_module_stop_v1(1)==OS_MODULE_BUSY);
    assert(os_module_release_v1(extra.token)==OS_MODULE_OK);
    for(unsigned i=0;i<OS_MODULE_MAX;++i) assert(os_module_stop_v1(i+1)==OS_MODULE_OK);
    assert(journal_used==2*OS_MODULE_MAX);
    for(unsigned i=0;i<OS_MODULE_MAX;++i)
        assert(journal[OS_MODULE_MAX+i]==-(int)(i+1));
}

int main(void) {
    const struct {const char *name;void (*run)(void);} cases[] = {
        {"graph, dependency-order startup, held refs, stale ref tokens and restart",graph_order_and_refs},
        {"optional missing dependency, cycles and incompatible ABI preserve required console",optional_graph_failures},
        {"required partial initialization exhaustion rolls back resources in reverse",required_resource_failure},
        {"required missing dependency aborts after reverse cleanup",required_missing},
        {"optional initialization failure isolates dependants; retry can recover",optional_partial_resource_failure},
        {"duplicate, malformed, oversized registration and empty catalog",malformed_catalog},
        {"full-depth graph, registry capacity, interface ref limit",reference_capacity},
    };
    for(size_t i=0;i<sizeof cases/sizeof cases[0];++i) {
        /* Fresh singleton per simulated boot, with no public test reset. */
        pid_t pid=fork();
        assert(pid>=0);
        if(pid==0){cases[i].run();_exit(0);}
        int result=0;
        assert(waitpid(pid,&result,0)==pid);
        if(!WIFEXITED(result) || WEXITSTATUS(result)!=0) {
            fprintf(stderr,"FAIL: %s\n",cases[i].name);
            return 1;
        }
        printf("PASS: %s\n",cases[i].name);
        fflush(stdout);
    }
}
