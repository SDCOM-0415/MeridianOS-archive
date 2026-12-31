/* Host-only devices and private policy model. No login, key, account or session. */
#include <os/module_services.h>
#include <os/scheduler.h>
#include "installed_authority.h"
#include "installed_session.h"
#include <assert.h>
#include <string.h>
extern int fault(void);
extern void release_hook(void);
extern void acquired(void);
static uint64_t held;
static int32_t nothing(uint64_t a,uint32_t b,const char*c,uint32_t d,struct os_vfs_opened_v1*e) {
    (void)a;(void)b;(void)c;(void)d;(void)e;return -1;
}
int32_t os_vfs_open_installed_v1(uint64_t a,uint32_t b,const char*c,uint32_t d,struct os_vfs_opened_v1*e) {
    return nothing(a,b,c,d,e);
}
static struct os_vfs_module_v1 mock;
void os_vfs_reset_v1(void) { assert(!held); }
int os_module_acquire_v1(uint32_t id, uint32_t version, uint32_t min, struct os_module_ref_v1 *ref) {
    assert(!held && id==OS_MOD_VFS && version==OS_MODULE_ABI_V1 && os_scheduler_service_context_v1());
    acquired();
    if (fault()==13) return -1;
    mock.abi=(struct os_module_iface_v1){version,min};
    mock.open_path=fault()==14?nothing:os_vfs_open_installed_v1;
    *ref=(struct os_module_ref_v1){&mock.abi,++held};
    return 0;
}
int os_module_release_v1(uint64_t t) {
    assert(os_scheduler_service_context_v1() && t==1 && held==1);
    held=0;
    release_hook();
    return fault()==15 ? -1 : 0;
}
typedef struct os_init_identity_v1 Id;
typedef struct os_boot_scope_v1 Scope;
static Scope keep;
static uint64_t tty=0x530123, key=0x530124;
static Id child;
static bool bound;
static uint64_t hold(const Id *i,uint64_t r,uint64_t h,uint64_t a,uint64_t b,uint64_t c) {
    assert(i && i->actor.uid==996 && r==3 && (h==0 || h==4) && a && b && c);
    if (fault()==48) {tty=h?40:39;key=tty+1;}
    return tty;
}
static bool current(const Id *i,uint64_t t,const Id *j) {
    return fault()!=7 && i->actor.uid==996 && t==tty && (!j || j->actor.uid==999);
}
static void detach(const Id *i,uint64_t t,const Id *j) { (void)i;(void)t;(void)j; }
static void drop(const Id *i,uint64_t t) { (void)i;(void)t; }
static uint64_t reserve(const Scope *s) {
    assert(s && s->terminal==tty && s->root==3);keep=*s;return key;
}
static bool bind(const Scope *s,uint64_t k,const Id *j) {
    assert(!bound && !memcmp(s,&keep,sizeof keep) && k==key && j->actor.uid==999);
    child=*j;bound=true;return true;
}
static bool valid(const Scope *s,uint64_t k,const Id *j) {
    return fault()!=8 && !memcmp(s,&keep,sizeof keep) && k==key &&
        (j ? bound && !memcmp(j,&child,sizeof child) : !bound);
}
static void end(const Scope *s,uint64_t k,const Id *j) { (void)s;(void)k;(void)j; }
static void cancel(const Scope *s,uint64_t k) { (void)s;(void)k; }
static bool take(struct os_login_claim_v1 *p) { (void)p; assert(0); }
static struct os_login_binding_v1 readback(void) { assert(0); }
static bool commit(const struct os_login_binding_v1 *p) { (void)p; assert(0); }
static void release(const struct os_login_claim_v1 *p) { (void)p; assert(0); }
void sources(int session) {
    assert(os_process_boot_terminal_v1((struct os_boot_terminal_v1){
        1,48,hold,current,current,detach,drop}));
    assert(os_process_boot_credentials_v1((struct os_boot_credentials_v1){
        1,48,reserve,bind,valid,end,cancel}));
    if(session) assert(os_process_login_source_v1((struct os_login_source_v1){
        1,40,take,readback,commit,release}));
    assert(os_process_boot_authority_v1());
}

/* The physical device is synthetic. Only isolate, never begin input. */
#include "protected_console.h"
static bool dev_hold(uint64_t id){assert(id==1);return true;}
static bool dev_current(uint64_t id){assert(id==1);return fault()!=7;}
static bool dev_mode(uint64_t id,uint32_t phase){assert(id==1 && phase==OS_CONSOLE_ISOLATE);return true;}
static uint32_t dev_next(uint64_t id){(void)id;assert(0);}
static bool dev_output(uint64_t id,const uint8_t *p,uint32_t n){(void)id;(void)p;(void)n;assert(0);}
static void dev_release(uint64_t id){assert(id==1);}
void device(void){
    assert(os_console_source_v1((struct os_console_device_v1){
        1,56,dev_hold,dev_current,dev_mode,dev_next,dev_output,dev_release}));
    assert(os_process_boot_terminal_v1((struct os_boot_terminal_v1){
        1,48,os_console_hold_v1,os_console_bind_v1,os_console_current_v1,os_console_detach_v1,os_console_release_v1}));
}
/* Any attempt to check a Shell task in these pre-READY tests is fatal. */
bool os_scheduler_shell_reserved_v1(uint64_t t,uint64_t k){(void)t;(void)k;assert(0);}
uint64_t os_scheduler_shell_tick_v1(uint64_t t,uint64_t k){(void)t;(void)k;assert(0);}
