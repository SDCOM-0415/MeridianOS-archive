/* Linux host boundary only. Real kernel registration checks and callbacks.
 * No boot, authentication, private input, session or authorization source. */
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
static uint32_t depth, mode, reads;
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
bool os_preempt_enable_v1(void) {assert(depth); --depth; return true;}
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
    assert(!depth && held && e.view==11 && e.inventory==12 && out && ++reads==1);
    host_observe(out);
    return mode!=11;
}
int os_module_release_v1(uint64_t t) {assert(!depth && held && t==43); held=false; return 0;}
void os_installed_stop_v1(void) {abort();}
void os_vfs_reset_v1(void) {abort();}
uint64_t os_ticks(void) {return 3;}
const uint32_t os_process_tick_hz_v1=100;
bool os_scheduler_process_live_v1(uint64_t t) {(void)t; abort();}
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

/* No live console or session is claimed. Tables exercise registration
 * only; the synthetic host never runs a user or submits an attempt. */
static bool deny(uint64_t t) {(void)t;return false;}
static bool set(uint64_t t,uint32_t ph) {(void)t;(void)ph;return false;}
static uint32_t next(uint64_t t) {(void)t;abort();}
static bool output(uint64_t t,const uint8_t *p,uint32_t n) {(void)t;(void)p;(void)n;abort();}
static void end(uint64_t t) {(void)t;abort();}
static bool vault(const struct os_console_binding_v1 *b) {(void)b;return false;}
static bool deposit(const struct os_console_binding_v1 *b,const uint8_t n[24],const uint8_t *p,
                    uint32_t z) {(void)b;(void)n;(void)p;(void)z;abort();}
static void discard(const struct os_console_binding_v1 *b) {(void)b;abort();}
static bool take(struct os_login_claim_v1 *c) {(void)c;return false;}
static struct os_login_binding_v1 current(void) {return (struct os_login_binding_v1){0};}
static bool commit(const struct os_login_binding_v1 *b) {(void)b;return false;}
static void release(const struct os_login_claim_v1 *c) {(void)c;abort();}
static uint64_t none(void) {return 0;}
static struct os_session_grant_v1 never(uint64_t id) {(void)id; return (struct os_session_grant_v1){0};}

void setup(uint32_t m,uint32_t layout) {
    mode=m; mounts=(struct os_storage_mounts_v1){13,layout==1?0:14};
    const struct os_console_device_v1 device={1,sizeof device,deny,deny,set,next,output,end};
    const struct os_console_vault_v1 v={1,sizeof v,vault,deposit,discard};
    const struct os_login_source_v1 src={1,sizeof src,take,current,commit,release};
    const struct os_session_source_v1 ordinary={1,sizeof ordinary,none,never};
    const struct os_boot_terminal_v1 tty={1,sizeof tty,os_console_hold_v1,os_console_bind_v1,
        os_console_current_v1,os_console_detach_v1,os_console_release_v1};
    assert(!os_console_vault_registered_v1() && !os_process_login_source_registered_v1());
    if (mode!=1) assert(os_console_source_v1(device));
    if (mode!=2) assert(os_console_vault_v1(v)==(mode!=1));
    if (mode==3) assert(os_process_session_source_v1(ordinary));
    else if(mode!=4) assert(os_process_login_source_v1(src));
    assert(os_console_vault_registered_v1()==(mode!=1 && mode!=2));
    assert(os_process_login_source_registered_v1()==(mode!=3 && mode!=4));
    if(mode!=8) assert(os_process_boot_terminal_v1(tty));
    if(mode==5) assert(os_process_boot_authority_v1());
    if(mode==6) published=true;
    if(mode==7) task=18;
}
void publish(void) {
    assert(!depth && !held && owner.version==1);
    if(mode!=9) assert(os_process_boot_authority_v1());
    published=true;
    if(mode==10) mounts.root=0;
    if(mode==12) mounts.home=mounts.home?0:14;
    if(mode==13) epoch.inventory=epoch.view;
    assert(!os_console_vault_registered_v1() && !os_process_login_source_registered_v1());
}
void stale(uint32_t field) {
    if(field==1) ++epoch.view;
    if(field==2) ++epoch.inventory;
    if(field==3) ++mounts.root;
    if(field==4) ++mounts.home;
}
void check_done(uint32_t count) {assert(!depth && !held && reads==count);}
void worker_context(bool worker) {task=worker?18:17;}

uint64_t try_hold(const struct os_boot_scope_v1 *b) {
    assert(!depth && owner.reserve); ++depth;
    uint64_t key=owner.reserve(b); --depth; return key;
}
bool use(unsigned op,const struct os_boot_scope_v1 *b,uint64_t key,
         const struct os_init_identity_v1 *w) {
    assert(!depth && owner.current); ++depth;
    bool ok=false;
    if (op==1) ok=owner.bind(b,key,w);
    else if(op==2) ok=owner.current(b,key,w);
    else if(op==3) owner.detach(b,key,w);
    else if(op==4) owner.release(b,key);
    else abort();
    --depth; return ok;
}
