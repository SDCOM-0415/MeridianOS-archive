/* Synthetic host I/O and scheduler boundary only. No real media, keys,
 * deployment, firmware, or CPU transition. Exercise built bare native.o. */
#define _GNU_SOURCE
#include <os/module_services.h>
#include <os/scheduler.h>
#include <os/user_space.h>
#include "installed_authority.h"
#include "installed_session.h"
#include "protected_console.h"
#include <assert.h>
#include <stdlib.h>
#include <string.h>
#include <ucontext.h>
static uint64_t held;
static bool pair_active;
static int acquire_pair(uint32_t n,struct os_module_ref_v1 *out);
int32_t os_vfs_open_installed_v1(uint64_t a,uint32_t b,const char*c,uint32_t d,struct os_vfs_opened_v1*e) {
    (void)a;(void)b;(void)c;(void)d;(void)e;abort();
}
static struct os_vfs_module_v1 mock;
void os_vfs_reset_v1(void) { assert(!held); }
int os_module_acquire_v1(uint32_t id, uint32_t version, uint32_t min, struct os_module_ref_v1 *ref) {
    assert(version==OS_MODULE_ABI_V1);
    if(id==OS_MOD_PTY)return acquire_pair(min,ref);
    assert(!held && id==OS_MOD_VFS && os_scheduler_service_context_v1());
    mock.abi=(struct os_module_iface_v1){version,min};
    mock.open_path=os_vfs_open_installed_v1;
    *ref=(struct os_module_ref_v1){&mock.abi,++held};
    return 0;
}
int os_module_release_v1(uint64_t t) {
    if(t==44){assert(pair_active && os_thread_can_park_v1());pair_active=false;return 0;}
    assert(os_scheduler_service_context_v1() && t==1 && held==1);
    held=0;return 0;
}
static unsigned phase, prompts, draws, sealed;
static uint8_t keys[42]="specimen\r";
static unsigned consumed;
void set_sample(const uint8_t *p,int mode){if(mode==8)keys[0]='z';memcpy(keys+9,p,32);keys[41]='\r';}
static bool dev_hold(uint64_t id){assert(id==1);return true;}
static bool dev_current(uint64_t id){assert(id==1);return true;}
static bool dev_mode(uint64_t id,uint32_t v){
    assert(id==1 && os_thread_can_park_v1() && v<=OS_CONSOLE_SESSION);
    phase=v;
    if(v==OS_CONSOLE_NAME){assert(os_thread_current_v1()==103);++prompts;}
    if(v==OS_CONSOLE_SECRET || v==OS_CONSOLE_SESSION)assert(os_thread_current_v1()==77);
    if(v==OS_CONSOLE_SESSION)++sealed;
    return true;
}
static uint32_t dev_next(uint64_t id){
    assert(id==1 && os_thread_current_v1()==77 && os_thread_can_park_v1());
    if(consumed==sizeof keys || prompts!=1 || !phase)return OS_CONSOLE_EMPTY;
    assert((consumed<9 && phase==OS_CONSOLE_NAME)||(consumed>=9 && phase==OS_CONSOLE_SECRET));
    const uint8_t key=keys[consumed];keys[consumed++]=0;return key;
}
static bool dev_output(uint64_t id,const uint8_t *p,uint32_t n){(void)id;(void)p;(void)n;abort();}
static void dev_release(uint64_t id){assert(id==1);}
extern bool os_pty_init_v1(void *,const void *const *,size_t);
void device(void){
    assert(os_pty_init_v1(NULL,NULL,0));
    assert(os_console_source_v1((struct os_console_device_v1){
        1,56,dev_hold,dev_current,dev_mode,dev_next,dev_output,dev_release}));
    assert(os_process_boot_terminal_v1((struct os_boot_terminal_v1){
        1,48,os_console_hold_v1,os_console_bind_v1,os_console_current_v1,os_console_detach_v1,os_console_release_v1}));
}
uint32_t count_prompts(void){return prompts;}
uint32_t console_mode(void){return phase;}
void verify_io(int mode){
    assert(!phase && !held && !pair_active);
    assert(sealed==(mode==3||mode==5||mode==6) && draws==(mode>=2 && mode<=6));
    assert(consumed==(mode==0?0:(mode==1||mode==11)?5:42));
}
extern bool os_console_consume_draw_v1(const struct os_console_binding_v1 *);
bool os_installed_borrow_login_random_v1(const struct os_console_binding_v1 *b,uint8_t out[16]){
    assert(!held && os_scheduler_service_context_v1() && b->lease.terminal==1 &&
           b->request==1 && !b->session && !b->pty && !draws++);
    assert(os_console_consume_draw_v1(b));
    memset(out,17,16);return true;
}

static ucontext_t supervisor,child;
static _Alignas(16) unsigned char stack[512*1024];
extern void host_logind(void);
void boot_child(void){
    assert(!getcontext(&child));
    child.uc_stack.ss_sp=stack;
    child.uc_stack.ss_size=sizeof stack;
    child.uc_link=&supervisor;
    makecontext(&child,host_logind,0);
    assert(!swapcontext(&supervisor,&child));
}
void resume_child(void){assert(!swapcontext(&supervisor,&child));}
void yield_child(void){assert(!swapcontext(&child,&supervisor));}
static _Alignas(4096) uint64_t root_table[512];
uint64_t os_arch_user_kernel_root_v1(void){return (uintptr_t)root_table;}
extern void os_pty_fini_v1(void *);
extern struct os_pty_pair_v1 os_pty_open_v1(const void *,const void *);
extern uint32_t os_pty_set_input_v1(const void *,struct os_pty_handle_v1,uint32_t);
extern uint32_t os_pty_close_v1(const void *,struct os_pty_handle_v1);
extern struct os_pty_read_v1 os_pty_read_v1(const void *,struct os_pty_handle_v1,uint32_t);
extern uint32_t os_pty_write_v1(const void *,struct os_pty_handle_v1,uint32_t,struct os_pty_data_v1);
static int acquire_pair(uint32_t n,struct os_module_ref_v1 *out) {
    assert(os_thread_can_park_v1()&&!held&&!pair_active&&n==48);
    static const struct os_pty_module_v1 tty={{1,48},os_pty_open_v1,os_pty_write_v1,
        os_pty_read_v1,os_pty_close_v1,os_pty_set_input_v1,NULL,NULL};
    *out=(struct os_module_ref_v1){&tty.abi,44};
    pair_active=true;
    return 0;
}
static _Alignas(4096) uint8_t frames[80][4096];
static int uses[80];
uint64_t os_user_frame_alloc_v1(bool table){
    extern unsigned host_depth(void);
    assert(os_thread_current_v1()==77 && host_depth()>0);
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
_Noreturn void os_thread_exit(void){abort();}
uint64_t os_scheduler_native_switches_v1(void){abort();}
