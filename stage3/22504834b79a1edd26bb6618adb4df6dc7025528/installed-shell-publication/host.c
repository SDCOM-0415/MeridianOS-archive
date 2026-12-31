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
extern bool __real_os_process_login_issuer_v1(struct os_login_source_v1 x);
bool __wrap_os_process_login_issuer_v1(struct os_login_source_v1 x) {
    assert(!provider.version && x.version==1 && x.size==sizeof x);
    if(!__real_os_process_login_issuer_v1(x)) return false;
    provider=x;
    return true;
}
extern void session_edge(unsigned);

extern unsigned host_depth(void);
extern void host_init(void);
extern void context(uint64_t);
#define depth host_depth()

static bool published, held, pair_active;
static unsigned loans;
static int acquire_pair(uint32_t n,struct os_module_ref_v1 *out);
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
    if(id==OS_MOD_PTY) return acquire_pair(n,out);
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
    if (!os_process_boot_login_eligible_v1(e)) return false;
    assert(++reads < 12);
    assert(os_scheduler_service_context_v1());
    host_observe(out);
    return true;
}
int os_module_release_v1(uint64_t t) {
    if(t==44){assert(pair_active && depth==1);pair_active=false;return 0;}
    assert(!depth && held && t==43);held=false;return 0;
}
void os_installed_stop_v1(void) {abort();}
void os_vfs_reset_v1(void) {abort();}
static uint64_t now=100;
void clock_at(uint64_t n) {now=n;}
uint64_t os_ticks(void) {return now;}

static unsigned lost;
void lose(unsigned code) {lost=code;}
struct user_space {const void *p; uint64_t token;};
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
        if(which==344)return false;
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
static unsigned taken;
static bool take(struct os_login_claim_v1 *c) {
    assert(which==340 && depth==1 && c && !taken++);
    return false;
}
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
    assert(os_console_source_v1(device));
    if(m==340)assert(os_process_login_source_v1(src));
    assert(os_process_boot_terminal_v1(tty));
}
extern bool os_pty_init_v1(void *,const void *const *,size_t);
void publish(void) {
    assert(os_pty_init_v1(NULL,NULL,0));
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
void finish(const struct os_boot_scope_v1 *b,const struct os_init_identity_v1 *w){
    enter(17);
    owner.detach(b,201,w);
    os_console_detach_v1(&b->init,1,w);
    owner.release(b,201);
    os_console_release_v1(&b->init,1);
    leave();
    assert(!connected&&phase==OS_CONSOLE_ISOLATE);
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
    memset(out,17,16);
    return true;
}

/* The simulator only supplies the service and storage boundary. The
 * installation handoff, ELF, page tables, seal and confirmation are real. */
extern void os_pty_fini_v1(void *);
extern struct os_pty_pair_v1 os_pty_open_v1(const void *,const void *);
extern uint32_t os_pty_set_input_v1(const void *,struct os_pty_handle_v1,uint32_t);
extern uint32_t os_pty_close_v1(const void *,struct os_pty_handle_v1);
extern struct os_pty_read_v1 os_pty_read_v1(const void *,struct os_pty_handle_v1,uint32_t);
extern uint32_t os_pty_write_v1(const void *,struct os_pty_handle_v1,uint32_t,struct os_pty_data_v1);
static int acquire_pair(uint32_t n,struct os_module_ref_v1 *out) {
    assert(depth==1&&!held&&!pair_active&&n==48);
    if(which==307)return OS_MODULE_NOT_ACTIVE;
    static const struct os_pty_module_v1 tty={{1,48},os_pty_open_v1,os_pty_write_v1,
        os_pty_read_v1,os_pty_close_v1,os_pty_set_input_v1,NULL,NULL};
    *out=(struct os_module_ref_v1){&tty.abi,44};
    pair_active=true;
    return 0;
}
static _Alignas(4096) uint8_t frames[80][4096];
static int uses[80];
uint64_t os_user_frame_alloc_v1(bool table){
    assert(depth>0);
    if(which==306)return 0;
    for(int i=0;i<80;i++)if(!uses[i]){
        uses[i]=table?1:2;memset(frames[i],0,4096);return (uintptr_t)frames[i];
    }
    abort();
}
bool os_user_frame_owned_v1(uint64_t p,bool table) {
    for(int i=0;i<80;i++)if(p==(uintptr_t)frames[i])return uses[i]==(table?1:2);
    return false;
}
bool os_user_frame_free_v1(uint64_t p,bool table) {
    assert(os_user_frame_owned_v1(p,table));
    for(int i=0;i<80;i++)if(p==(uintptr_t)frames[i]){uses[i]=0;return true;}
    return false;
}
uint32_t os_x86_native_turn_v1(void){abort();}
const uint32_t os_x86_clean_fx_v1[128]={0};
bool service(uint8_t *out) {
    if(!lease.terminal)return false;
    assert(depth==1);
    memcpy(out,&lease,sizeof lease);
    if(which==315 && loans)out[232]=0;
    if(which==316 && loans)out[192]^=1;
    if(which==317 && loans)out[96]^=1;
    return true;
}
typedef bool (*Stage)(struct os_storage_epoch_v1,uint32_t,const uint8_t *,size_t);
bool os_installed_lend_child_v1(struct os_storage_epoch_v1 e,uint64_t init,uint32_t role,Stage stage){
    assert(!depth&&held && init==1 && role==1 && e.view==11 && e.inventory==12);
    assert(!loans++);
    if(which==302)return false;
    static _Alignas(8) uint8_t image[65537];
    FILE *fp=fopen("build/native-mrdsh/mrdsh","rb");assert(fp);
    size_t n=fread(image,1,sizeof image,fp);assert(feof(fp)&&n&&n<=65536);fclose(fp);
    if(which==303)image[n-1]^=1;
    if(which==304)++e.view;
    if(which==305)role=5;
    bool ok=stage(e,role,image,n);
    if(which==308)clock_at(3100);
    if(which==309)stale(3);
    if(which==310)lose(4);
    if(which==311){assert(ok&&!stage(e,role,image,n));return false;}
    return ok;
}
struct streams {uint64_t session,generation,local[3];};
bool __real_os_user_space_shell_seal_v1(struct os_user_space_v1,const void*,const void*,uint64_t,struct streams);
static unsigned sealed,issued;
bool __wrap_os_user_space_shell_seal_v1(struct os_user_space_v1 s,const void *o,const void *r,
    uint64_t t,struct streams l) {
    assert(depth==1 && !held && pair_active && phase==OS_CONSOLE_SESSION);
    assert(l.session==701 && l.generation && l.local[0] && l.local[1] && l.local[2]);
    if(which==337){uint64_t x=l.local[1];l.local[1]=l.local[2];l.local[2]=x;}
    if(which==338)++l.session;
    if(which==339)++l.generation;
    if(which==312)l.local[1]=0;
    if(which==313)t++;
    bool ok=__real_os_user_space_shell_seal_v1(s,o,r,t,l);
    if(ok)++sealed;
    return ok;
}
extern void __real_os_scheduler_init_finish_v1(uint64_t,struct os_user_space_v1,bool);
extern void exit_shell(void);
void __wrap_os_scheduler_init_finish_v1(uint64_t task,struct os_user_space_v1 space,bool commit){
    assert(depth==1);
    if(commit) {
        assert(sealed==1 && !issued++);
        if(which==318)clock_at(3100);
        if(which==319)clock_at(3099);
        if(which==320)clock_at(99);
    }
    __real_os_scheduler_init_finish_v1(task,space,commit);
    if(!commit)return;
    if(which==321)exit_shell();
    if(which==322){assert(uses[0]==1);frames[0][0]^=1;}
    if(which==323)stale(4);
    if(which==324)no_ready();
}
extern bool __real_os_process_login_publish_v1(const struct os_login_claim_v1 *);
extern void shell_poll(void);
void ordinary(void) {
    struct os_login_claim_v1 claim={0};
    lease.terminal=1;
    assert(os_process_login_source_registered_v1() && !taken);
    assert(!__real_os_process_login_publish_v1(&claim) && !taken);
    shell_poll();
    assert(taken==1 && !loans && !pair_active);
}
bool __wrap_os_process_login_publish_v1(const struct os_login_claim_v1 *c){
    if(!c)return __real_os_process_login_publish_v1(NULL);
    assert(!depth && !held);
    struct os_login_claim_v1 claim=*c;
    if(which==301)claim.request++;
    bool good=__real_os_process_login_publish_v1(&claim);
    if(which>=325&&which<=330)assert(good&&issued);
    if(which==345) {
        // A worker cannot use the provisional binding before delivery.
        assert(good&&issued);
        context(32);assert(os_preempt_disable_v1());
        struct os_login_binding_v1 b=provider.current();
        assert(!b.login.grant.session && !b.pty);
        assert(os_preempt_enable_v1());context(17);
    }
    if(which==325)return false;
    if(which==326)exit_shell();
    if(which==327)clock_at(3100);
    if(which==328)no_ready();
    if(which==329)lose(4);
    if(which==330)stale(1);
    return good;
}
bool healthy(void) {
    struct os_pty_data_v1 data={{'o','k','\n'}};
    if(os_process_session_pty_input_v1(701,3,data)!=OS_PTY_OK)return false;
    struct os_pty_read_v1 r=os_process_session_pty_output_v1(701,64);
    assert(r.status==OS_PTY_OK && r.bytes==3 && !memcmp(r.payload.data,data.data,3));
    return true;
}
void check_ledger(bool success) {
    assert(!held && !depth && !pair_active && !healthy());
    if(success || (which>=318 && which<=330) || (which>=337 && which<=339) || which==345)
        assert(loans==1 && issued==1 && sealed==1);
    if(which==301 || (which>=334 && which<=336) || which==314)assert(!loans);
    if(which>=341 && which<=344)assert(loans && !sealed && !issued);
    if(!sealed)for(unsigned i=0;i<80;i++)assert(!uses[i]);
    if(which==322)frames[0][0]^=1;
    if(issued){
        if(which!=321 && which!=326 && which!=333)exit_shell();
        assert(os_process_poll_v1());
        shell_poll();
        for(unsigned i=0;i<80;i++)assert(!uses[i]);
    }
    os_pty_fini_v1(NULL);
}
unsigned console_mode(void){return phase;}
