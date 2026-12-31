/* Linux host boundary only. Real kernel registration checks and callbacks.
 * No boot, real device, deployed credential, service group or ordinary session. */
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <os/module_services.h>
#include <os/installed_selection.h>
#include <os/scheduler.h>
#include "installed_authority.h"
#include "installed_session.h"
#include "protected_console.h"
#include "installed_login_files.h"

_Static_assert(sizeof(struct os_boot_scope_v1)==208 && sizeof(struct os_init_identity_v1)==96,
               "boot credential ABI");
static uint32_t depth, reads, phase;
static uint64_t task=17;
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
bool os_scheduler_service_context_v1(void) {return !depth && task==17;}
bool os_scheduler_installed_console_v1(void) {return depth==1 && task==17;}
bool os_thread_can_park_v1(void) {return depth==1;}
uint64_t os_thread_current_v1(void) {return task;}
bool os_preempt_disable_v1(void) {++depth; assert(depth<3); return true;}
extern void before_release(void);
bool os_preempt_enable_v1(void) {assert(depth); before_release(); --depth; return true;}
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
    assert(!depth && held && e.view==11 && e.inventory==12 && out && ++reads<12);
    host_observe(out);
    return true;
}
int os_module_release_v1(uint64_t t) {assert(!depth && held && t==43); held=false; return 0;}
void os_installed_stop_v1(void) {abort();}
void os_vfs_reset_v1(void) {abort();}
static uint64_t now=100;
void clock_at(uint64_t n) {now=n;}
uint64_t os_ticks(void) {return now;}
const uint32_t os_process_tick_hz_v1=100;
static unsigned lost;
void lose(unsigned which){lost=which;}
bool os_scheduler_process_live_v1(uint64_t t) {
    assert(depth==1);
    return (t==22 && lost!=1) || (t==32 && lost!=2) || (t==18 && lost==3);
}
struct user_space {const void *p; uint64_t token;};
bool os_scheduler_installed_reserved_v1(uint64_t t,struct user_space s,uint32_t role) {
    (void)t; (void)s; (void)role; abort();
}
bool os_scheduler_installed_parked_v1(uint64_t t,struct user_space s,const void *q) {
    (void)t; (void)s; (void)q; abort();
}
bool os_scheduler_native_current_v1(uint64_t t,struct user_space s) {(void)t;(void)s;abort();}
bool os_user_space_installed_live_v1(struct user_space s,uint64_t t,uint32_t r) {
    (void)t;(void)s;(void)r;abort();
}
bool os_user_space_installed_output_v1(struct user_space s,uint64_t t,uint32_t r,const void *q,
                                        uint64_t a,uint32_t n,uint32_t m,const uint8_t *p) {
    (void)t;(void)s;(void)r;(void)q;(void)a;(void)n;(void)m;(void)p;abort();
}
bool os_thread_wake_v1(uint64_t t,const void *q,bool cancel) {(void)t;(void)q;(void)cancel; abort();}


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
    assert(depth==1 && task==17 && !connected && t==1);
    connected=true;
    return true;
}
static bool status(uint64_t t) {assert(depth==1 && t==1); return connected && lost!=4;}
static bool set(uint64_t t,uint32_t ph) {
    assert(depth==1 && t==1 && connected && ph<OS_CONSOLE_SESSION);
    key=OS_CONSOLE_EMPTY;phase=ph;return true;
}
static uint32_t next(uint64_t t) {
    assert(depth==1 && t==1 && connected && task==17);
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
    mounts=(struct os_storage_mounts_v1){13,layout==1?0:14};
    const struct os_console_device_v1 device={1,sizeof device,acquire,status,set,next,output,end};
    const struct os_login_source_v1 src={1,sizeof src,take,current,commit,release};
    const struct os_boot_terminal_v1 tty={1,sizeof tty,os_console_hold_v1,os_console_bind_v1,
        os_console_current_v1,os_console_detach_v1,os_console_release_v1};
    if(m!=80)assert(os_console_source_v1(device));
    if(m!=81)assert(os_process_login_source_v1(src));
    assert(os_process_boot_terminal_v1(tty));
    if(m==82)published=true;
}
void publish(void) {
    assert(!depth && !held && owner.version==1 && captured.version==1);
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
void context(uint64_t t) {assert(!depth && !held);task=t;}
void unguarded(void){assert(!depth && !held);}
void nested(bool guard){if(guard){assert(!depth);++depth;}else{assert(depth==1);--depth;}}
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
    assert(task==17 && key==OS_CONSOLE_EMPTY);
    key=k; assert(os_console_poll_protected_v1() && key==OS_CONSOLE_EMPTY);
}
void poll_empty(void){assert(task==17 && !os_console_poll_protected_v1());}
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
void callback(uint32_t op,uint64_t request,uint64_t deadline) {
    Binding b={.lease=lease,.request=request,.deadline=deadline};
    uint8_t name[24]="specimen", bytes[257];
    memset(bytes,32,sizeof bytes);
    enter(op==6?17:32);
    if(op==0) captured.discard(&b);
    else if(op==1 || op==2 || op==3 || op==4 || op==5 || op==6 || op==7 || op==8 || op==9) {
        if(op==4) name[23]=1;
        if(op==5) bytes[16]=0;
        if(op==9) bytes[1]=127;
        assert(!captured.deposit(&b,op==7?NULL:name,op==8?NULL:bytes,op==2?14:op==3?257:32));
    } else {
        if(op==10)b.leader.task=66;
        if(op==11)b.pty=7;
        if(op==12)b.session=11;
        if(op==13)b.deadline++;
        if(op>=20 && op<50){
            _Static_assert(sizeof b.lease==240,"lease size");
            ((uint8_t *)&b.lease)[8*(op-20)]^=1;
        }
        assert(!captured.current(&b));
    }
    leave();
}
/* A session must never be consulted or staged during this test. */
bool os_user_space_shell_live_v1(struct user_space s,uint64_t t,uint64_t x,uint64_t y) {
    (void)s;(void)t;(void)x;(void)y;abort();
}
