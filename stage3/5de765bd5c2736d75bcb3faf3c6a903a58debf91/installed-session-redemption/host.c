/* Linux host boundary only. Real kernel registration checks and callbacks.
 * Synthetic service and storage boundary, no boot or user-mode execution. */
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <os/module_services.h>
#include <os/installed_selection.h>
#include <os/scheduler.h>
#include <os/user_space.h>
#include "installed_authority.h"
#include "installed_session.h"
#include "protected_console.h"
#include "installed_login_files.h"

_Static_assert(sizeof(struct os_boot_scope_v1)==208 && sizeof(struct os_init_identity_v1)==96,
               "boot credential ABI");
static unsigned reads,phase,which;
static struct os_login_source_v1 provider;
extern bool __real_os_process_login_source_v1(struct os_login_source_v1 x);
bool __wrap_os_process_login_source_v1(struct os_login_source_v1 x) {
    assert(!provider.version && x.version==1 && x.size==sizeof x);
    if(!__real_os_process_login_source_v1(x)) return false;
    provider=x;
    return true;
}
extern void session_edge(unsigned);

extern unsigned host_depth(void);
extern void host_init(void);
extern void context(uint64_t);
#define depth host_depth()
extern void hook(unsigned);

static bool published, held;
static struct os_storage_epoch_v1 epoch={11,12};
static struct os_storage_mounts_v1 mounts;
static struct os_boot_credentials_v1 owner;
extern bool __real_os_process_boot_credentials_v1(struct os_boot_credentials_v1 c);
extern void host_observe(void *p);

bool __wrap_os_process_boot_credentials_v1(struct os_boot_credentials_v1 c) {
    assert(!depth && c.size==sizeof c && c.version==1 && !owner.version);
    if (!__real_os_process_boot_credentials_v1(c)) return false;
    owner=c;
    return true;
}
_Noreturn void os_panic(const char *why) {fprintf(stderr,"unexpected panic: %s\n",why); abort();}
bool os_installed_init_source_open_v1(void) {return !published && os_scheduler_service_context_v1();}
bool os_installed_storage_source_v1(struct os_storage_source_v1 x) {
    assert(os_installed_init_source_open_v1() && x.live && x.pending && x.finish); return true;
}
struct os_storage_epoch_v1 os_installed_storage_epoch_v1(void) {
    return published?epoch:(struct os_storage_epoch_v1){0};
}
bool os_installed_storage_committed_v1(struct os_storage_epoch_v1 e) {
    assert(depth==1);
    return published && e.view==epoch.view && e.inventory==epoch.inventory;
}
struct os_storage_mounts_v1 os_installed_storage_mounts_v1(struct os_storage_epoch_v1 e) {
    return os_installed_storage_committed_v1(e)?mounts:(struct os_storage_mounts_v1){0};
}
int32_t os_vfs_open_installed_v1(uint64_t a,uint32_t b,const char *c,
                                 uint32_t d,struct os_vfs_opened_v1 *e) {
    (void)a;(void)b;(void)c;(void)d;(void)e; abort();
}
int os_module_acquire_v1(uint32_t id,uint32_t v,uint32_t n,struct os_module_ref_v1 *out) {
    const unsigned size=offsetof(struct os_vfs_module_v1,write_file_path);
    assert(!depth && !held && id==OS_MOD_VFS && v==OS_MODULE_ABI_V1 && n==size && out);
    static struct os_vfs_module_v1 t;
    t.abi.size=size; t.open_path=os_vfs_open_installed_v1;
    *out=(struct os_module_ref_v1){&t.abi,43}; held=true; return 0;
}
bool os_installed_load_login_v1(struct os_storage_epoch_v1 e,struct os_login_files_v1 *out) {
    assert(!depth && held && e.view==11 && e.inventory==12 && out);
    /* The storage adapter itself also checks eligibility after module acquisition. */
    extern bool os_process_boot_login_eligible_v1(struct os_storage_epoch_v1);
    if (reads==1 && which==24) hook(6);
    if (!os_process_boot_login_eligible_v1(e)) return false;
    assert(++reads < 12);
    assert(os_scheduler_service_context_v1());
    host_observe(out);hook(reads);
    return true;
}
int os_module_release_v1(uint64_t t) {assert(!depth && held && t==43); held=false; return 0;}
void os_installed_stop_v1(void) {abort();}
void os_vfs_reset_v1(void) {abort();}
static uint64_t now=100;
void clock_at(uint64_t n) {now=n;}
uint64_t os_ticks(void) {return now;}

static unsigned lost;
void lose(unsigned code) {lost=code;}
struct user_space {const void *p; uint64_t token;};
bool os_user_space_installed_live_v1(struct user_space s,uint64_t t,uint32_t r) {
    (void)t;(void)s;(void)r;abort();
}
bool os_user_space_installed_output_v1(struct user_space s,uint64_t t,uint32_t r,const void *q,
                                        uint64_t a,uint32_t n,uint32_t m,const uint8_t *p) {
    (void)t;(void)s;(void)r;(void)q;(void)a;(void)n;(void)m;(void)p;abort();
}
typedef struct os_console_binding_v1 Binding;
static struct os_console_lease_v1 lease;
static struct os_console_vault_v1 captured;
static uint32_t key=OS_CONSOLE_EMPTY;
static bool connected;
extern bool __real_os_console_vault_v1(struct os_console_vault_v1 x);
bool __wrap_os_console_vault_v1(struct os_console_vault_v1 x) {
    assert(!depth && x.version==1 && sizeof x==x.size);
    if (!__real_os_console_vault_v1(x)) return false;
    captured=x;
    return true;
}
static bool acquire(uint64_t t) {
    assert(depth==1 && os_thread_current_v1()==17 && !connected && t==1);
    connected=true;
    return true;
}
static bool status(uint64_t t) {assert(depth==1 && t==1); return connected && lost!=4;}
static bool set(uint64_t t,uint32_t ph) {
    assert(depth==1 && t==1 && connected && ph<=OS_CONSOLE_SESSION);
    if(ph==OS_CONSOLE_SESSION) {
        assert(which>=200 && os_thread_current_v1()==17);
        session_edge(which);
        if(which==235)return false;
    }
    key=OS_CONSOLE_EMPTY;phase=ph;return true;
}
static uint32_t next(uint64_t t) {
    assert(depth==1 && t==1 && connected && os_thread_current_v1()==17);
    uint32_t x=key;key=OS_CONSOLE_EMPTY;
    return x;
}
static bool output(uint64_t t,const uint8_t *p,uint32_t n) {(void)t;(void)p;(void)n;abort();}
static void end(uint64_t t) {assert(depth==1&&t==1&&connected);connected=false;}
static bool take(struct os_login_claim_v1 *c) {(void)c;return false;}
static struct os_login_binding_v1 current(void) {return (struct os_login_binding_v1){0};}
static bool commit(const struct os_login_binding_v1 *b) {(void)b;return false;}
static void release(const struct os_login_claim_v1 *c) {(void)c;abort();}

void setup(uint32_t m,uint32_t layout) {
    host_init();which=m;
    mounts=(struct os_storage_mounts_v1){13,layout==1?0:14};
    const struct os_console_device_v1 device={1,sizeof device,acquire,status,set,next,output,end};
    const struct os_login_source_v1 src={1,sizeof src,take,current,commit,release};
    const struct os_boot_terminal_v1 tty={1,sizeof tty,os_console_hold_v1,os_console_bind_v1,
        os_console_current_v1,os_console_detach_v1,os_console_release_v1};
    if(m!=80)assert(os_console_source_v1(device));
    if(m==81)assert(__real_os_process_login_source_v1(src));
    assert(os_process_boot_terminal_v1(tty));
    if(m==82)published=true;
}
void publish(void) {
    assert(!depth && !held && owner.version==1 && captured.version==1 && provider.version==1);
    assert(os_console_vault_registered_v1() && os_process_login_source_registered_v1());
    assert(os_process_boot_authority_v1());
    published=true;
}
void stale(uint32_t field) {
    if(field==1) ++epoch.view;
    if(field==2) ++epoch.inventory;
    if(field==3) ++mounts.root;
    if(field==4) ++mounts.home;
}
void unguarded(void){assert(!depth && !held);}
void check_done(uint32_t count) {assert(!depth && !held && reads==count && !connected);}
static void enter(uint64_t id){context(id);assert(os_preempt_disable_v1());}
static void leave(void){assert(depth==1 && os_preempt_enable_v1());context(17);}
void bind_device(const struct os_boot_scope_v1 *b,const struct os_init_identity_v1 *w) {
    enter(17);
    uint64_t t=os_console_hold_v1(&b->init,b->root,b->home,b->input,b->output,b->error);
    assert(t==b->terminal && owner.reserve(b)==201);
    assert(os_console_bind_v1(&b->init,t,w) && owner.bind(b,201,w));
    lease=(struct os_console_lease_v1){b->init,*w,b->input,b->output,b->error,b->root,b->home,t};
    leave();
}
bool begin(void){enter(32);bool r=os_console_begin_v1(&lease);leave();return r;}
void feed(uint32_t k){
    assert(os_thread_current_v1()==17 && key==OS_CONSOLE_EMPTY);
    key=k; assert(os_console_poll_protected_v1() && key==OS_CONSOLE_EMPTY);
}
void poll_empty(void){assert(os_thread_current_v1()==17 && !os_console_poll_protected_v1());}
uint32_t capture(uint64_t request,uint64_t deadline) {
    uint8_t name[24]={0};
    enter(32);
    uint32_t n=os_console_capture_v1(&lease,request,deadline,name);
    assert(n==8 || n==0 || n==UINT32_MAX);
    size_t first=n==8?8:0;
    for(size_t i=first;i<24;++i)assert(!name[i]);
    leave(); return n;
}
bool submit(uint64_t request){enter(32);bool r=os_console_submit_v1(&lease,request);leave();return r;}
void cancel(uint64_t request){enter(17);os_console_cancel_v1(&lease,request);leave();}
bool claim(uint64_t request,uint64_t deadline){
    Binding b={.lease=lease,.request=request,.deadline=deadline,.session=1};
    enter(17);bool r=os_console_claim_v1(&b);leave();return r;
}
void detach_provider(const struct os_boot_scope_v1 *b,const struct os_init_identity_v1 *w){
    enter(17);owner.detach(b,201,w);leave();
}
void finish(const struct os_boot_scope_v1 *b,const struct os_init_identity_v1 *w){
    enter(17);
    owner.detach(b,201,w);
    os_console_detach_v1(&b->init,1,w);
    owner.release(b,201);
    os_console_release_v1(&b->init,1);
    leave();
    assert(!connected&&phase==OS_CONSOLE_ISOLATE);
}
/* Do not treat host-side private callbacks as a real sealed Shell. */
bool os_user_space_shell_live_v1(struct user_space s,uint64_t t,uint64_t x,uint64_t y) {
    (void)s;(void)t;(void)x;(void)y;abort();
}

static bool live=true;
void no_ready(void){live=false;}
bool os_process_boot_login_live_v1(const struct os_init_identity_v1 *i,
    const struct os_init_identity_v1 *w,uint64_t terminal){
    assert(os_scheduler_service_context_v1() && !depth && !held && terminal==lease.terminal &&
        !memcmp(i,&lease.init,sizeof *i) && !memcmp(w,&lease.logind,sizeof *w));
    if(!live)return false;
    assert(os_preempt_disable_v1());
    const bool good=os_console_current_v1(i,terminal,w);
    assert(os_preempt_enable_v1());
    return good;
}
extern bool os_console_consume_draw_v1(const Binding *);
static unsigned draws;
unsigned drawn(void){return draws;}
bool os_installed_borrow_login_random_v1(const Binding *b,uint8_t out[16]){
    assert(!depth && !held && os_scheduler_service_context_v1() && b->lease.terminal==1 &&
           b->request==draws+1 && b->deadline==3100 && !b->session && !b->pty);
    assert(draws++<2 && os_console_consume_draw_v1(b) && !os_console_consume_draw_v1(b));
    if(which==31)return false;
    memset(out,which==32?0:which==33?255:17,16);
    hook(5);
    return true;
}

extern bool __real_os_preempt_enable_v1(void);
extern void before_release(void);
bool __wrap_os_preempt_enable_v1(void){
    before_release();
    return __real_os_preempt_enable_v1();
}

/* The real kernel and scheduler have registered this table. The harness
 * substitutes only the upper process issuer. Open an actual fresh PTY
 * with line echo. No guest call, user mapping, or Shell is simulated. */
extern bool os_pty_init_v1(void *,const void *const *,size_t);
extern void os_pty_fini_v1(void *);
extern struct os_pty_pair_v1 os_pty_open_v1(const void *,const void *);
extern uint32_t os_pty_set_input_v1(const void *,struct os_pty_handle_v1,uint32_t);
extern uint32_t os_pty_close_v1(const void *,struct os_pty_handle_v1);
extern struct os_pty_read_v1 os_pty_read_v1(const void *,struct os_pty_handle_v1,uint32_t);
extern uint32_t os_pty_write_v1(const void *,struct os_pty_handle_v1,uint32_t,struct os_pty_data_v1);
extern uint64_t os_scheduler_installed_reserve_v1(struct os_user_space_v1,uint32_t);
extern bool os_scheduler_shell_reserved_v1(uint64_t,uint64_t);
extern void os_scheduler_init_finish_v1(uint64_t,struct os_user_space_v1,bool);
static struct os_login_binding_v1 active,old;
static struct os_pty_pair_v1 pair;
static char master,slave;
static const struct os_user_space_v1 space={&master,55};
static bool on;
static bool same(bool expect) {
    const struct os_login_binding_v1 got=provider.current();
    const struct os_login_binding_v1 zero={0};
    if(!got.login.grant.session) {
        assert(!memcmp(&got,&zero,sizeof got));return !expect;
    }
    return expect && !memcmp(&got,&active,sizeof active);
}
bool view(uint64_t task) {
    enter(task);
    const bool ok=same(true);
    if(!ok)assert(same(false));
    leave();return ok;
}
void unchanged(void) {
    enter(32);
    const struct os_login_binding_v1 x=provider.current();
    assert(x.login.grant.session==0);
    leave();
}
bool src_take(uint64_t task,uint64_t number) {
    enter(task);
    struct os_login_claim_v1 dst={0};
    const bool ok=provider.take(&dst);
    if(ok) {
        struct os_session_grant_v1 g={.session=700+number,.view=11,.uid=1000,.gid=1000,.umask=077};
        if(which==277) {
            for(unsigned j=0;j<7;++j) g.extra[j]=1001+j;
            g.count=7;g.flags=1;
        }
        if(which==278) {g.extra[0]=1001;g.extra[1]=2000;g.count=2;g.umask=027;}
        assert(!memcmp(&dst,&lease,sizeof lease));
        assert(dst.request==number && dst.claim==73 && dst.account==24 && dst.password==39 &&
            dst.deadline==3100 && !memcmp(&dst.grant,&g,sizeof g));
        active=(struct os_login_binding_v1){.login=dst};
        assert(same(true) && !provider.take(&dst) && same(true));
    }
    leave();return ok;
}
void src_cancel(uint64_t worker) {
    enter(worker);
    provider.release(&active.login);provider.release(&active.login);
    assert(same(false));leave();
}
void src_late(void) {
    enter(17);
    assert(old.login.request==1 && active.login.request==2);
    provider.release(&old.login);
    assert(!provider.commit(&old) && same(true));
    assert(!provider.commit(NULL) && same(true));
    leave();
}
void pair_stop(void) {
    if(!on) return;
    assert(os_pty_close_v1(&master,pair.master)==OS_PTY_OK);
    assert(os_pty_close_v1(&slave,pair.slave)==OS_PTY_OK);
    os_pty_fini_v1(NULL);on=false;
}
static void fresh_pair(void) {
    assert(os_pty_init_v1(NULL,NULL,0));
    pair=os_pty_open_v1(&master,&slave);on=true;
    assert(pair.status==OS_PTY_OK && pair.master.generation &&
           pair.master.generation==pair.slave.generation);
    assert(os_pty_set_input_v1(&slave,pair.slave,OS_PTY_LINE_ECHO)==OS_PTY_OK);
    assert(os_pty_read_v1(&master,pair.master,64).status==OS_PTY_EMPTY);
    assert(os_pty_read_v1(&slave,pair.slave,64).status==OS_PTY_EMPTY);
}
void line(void) {
    assert(phase==OS_CONSOLE_SESSION && on);
    const struct os_pty_data_v1 msg={{'o','k','\n'}};
    assert(os_pty_write_v1(&master,pair.master,3,msg)==OS_PTY_OK);
    const struct os_pty_read_v1 r=os_pty_read_v1(&slave,pair.slave,64);
    assert(r.status==OS_PTY_OK && r.bytes==3 && !memcmp(r.payload.data,msg.data,3));
}
bool src_bind(unsigned test) {
    fresh_pair();
    enter(17);
    unsigned role=test==222?5:1;
    uint64_t task=os_scheduler_installed_reserve_v1(space,role);
    assert(task && os_scheduler_shell_reserved_v1(task,space.token)==(role==1));
    assert(!os_scheduler_shell_reserved_v1(task+1,space.token));
    assert(!os_scheduler_shell_reserved_v1(task,space.token+1));
    active.leader=(struct os_init_owner_v1){5,task,space.token,56};
    active.pty=pair.master.generation;
    struct os_login_binding_v1 b=active;
    switch(test) {
        case 223: ++b.leader.task;break;
        case 224: ++b.leader.space;break;
        case 225: b.leader.pid=1;break;
        case 226: b.leader.principal=34;break;
        case 227: b.pty=0;break;
        case 228: ++b.login.account;break;
        case 229: ++b.login.password;break;
        case 230: b.login.grant.flags=1;break;
        case 231: ++b.login.home;break;
        case 237: b.pty=old.pty;break;
        case 238: ++b.login.deadline;break;
        case 239: ++b.login.error;break;
        default: break;
    }
    bool success=provider.commit(&b);
    if(success) {
        assert(phase==OS_CONSOLE_SESSION && same(true) && !provider.commit(&b));
        old=active;
    } else assert(same(false));
    // Negative path models rollback by publisher after a successful
    // provisional commit (e.g. seal failure), not a reported delivery.
    const bool issued=success && test!=240;
    if(test==276){clock_at(110);assert(same(true));clock_at(105);}
    if(test==273)clock_at(3100);
    if(test==274)clock_at(3099);
    if(test==275)clock_at(99);
    os_scheduler_init_finish_v1(task,space,issued);
    if(test>=273 && test<=276)clock_at(5000);
    assert(!os_scheduler_shell_reserved_v1(task,space.token));
    if(test==240) {
        provider.release(&active.login);
        assert(phase==OS_CONSOLE_ISOLATE && same(false));
    }
    leave();
    return success;
}
unsigned console_mode(void){return phase;}
