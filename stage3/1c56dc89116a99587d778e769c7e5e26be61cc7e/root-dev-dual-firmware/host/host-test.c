// Host-only: actual Rust resident, mock kernel, no images, no loaded authority.
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <assert.h>
#include <string.h>
#include "installed_authority.h"
#include "installed_login_files.h"
#include "installed_session.h"
#include "protected_console.h"
typedef struct os_init_identity_v1 Identity;
typedef struct os_storage_epoch_v1 Epoch;
typedef struct os_storage_mounts_v1 Mounts;
typedef struct os_console_lease_v1 Lease;
typedef struct os_boot_scope_v1 Scope;
typedef struct os_console_binding_v1 Capture;
typedef struct { Lease lease; uint64_t key,alias,deadline,serial; } Open;
_Static_assert(sizeof(Open)==272 && sizeof(Scope)==208 && sizeof(Capture)==304, "layout");
extern bool os_installed_dev_register_v1(const uint8_t *);
extern bool os_installed_dev_review_v1(void);
extern void os_installed_dev_stop_v1(void);
extern bool os_installed_verifier_poll_v1(bool);
extern bool os_installed_login_capable_v1(const Open*);
extern bool os_installed_login_probe_v1(const Open*);
extern bool os_installed_login_ack_v1(const Open*);
extern bool os_installed_login_worker_v1(const Open*);
extern uint32_t os_installed_login_drive_v1(const Open*,uint32_t,uint64_t);
const uint32_t os_process_tick_hz_v1=100;
uint8_t os_installed_root_slot_v1[256], os_installed_policy_pins_v1[5][32];
static struct os_boot_credentials_v1 c;
static struct os_login_source_v1 issuer;
static struct os_console_vault_v1 vault;
static struct os_login_files_v1 file;
static Open proof;
static bool frozen=false,guard=false,worker=false,live=false,isolated=false,stable=true;
static unsigned records,prompts,checks;
static int mode;
static uint64_t tick=70;
static bool check_init(const Identity *i) { return !memcmp(&proof.lease.init,i,sizeof *i); }
static bool check_logind(const Identity *i) { return !memcmp(&proof.lease.logind,i,sizeof *i); }
uint64_t os_ticks(void) { return tick; }
bool os_scheduler_service_context_v1(void) { return !guard && !worker; }
bool os_scheduler_installed_console_v1(void) { return !worker && guard; }
bool os_preempt_disable_v1(void) { if(guard)return false; guard=true; return true; }
bool os_preempt_enable_v1(void) { assert(guard); guard=false; return true; }
bool os_thread_can_park_v1(void) { return guard; }
uint64_t os_thread_current_v1(void) { return worker?proof.lease.logind.actor.task:11; }
bool os_scheduler_process_live_v1(uint64_t t) {
    return guard && (t==proof.lease.init.actor.task || t==proof.lease.logind.actor.task);
}
bool os_installed_init_source_open_v1(void) {return !frozen && mode!=5;}
bool os_process_login_issuer_v1(struct os_login_source_v1 i) {
    if(mode==2 || issuer.version || i.version!=1 || i.size!=sizeof i)return false;
    issuer=i; return true;
}
bool os_process_login_source_registered_v1(void) { return issuer.version==1; }
bool os_console_vault_v1(struct os_console_vault_v1 v) {
    if(mode==3 || vault.version || v.version!=1 || v.size!=sizeof v)return false;
    vault=v; return true;
}
bool os_console_vault_registered_v1(void) { return vault.version==1; }
bool os_process_boot_credentials_v1(struct os_boot_credentials_v1 t) {
    if(mode==4 || c.version || t.version!=1 || t.size!=sizeof t)return false;
    c=t; return true;
}
Epoch os_installed_storage_epoch_v1(void) {assert(guard);return file.epoch;}
Mounts os_installed_storage_mounts_v1(Epoch e) {
    assert(guard);
    if(!stable || memcmp(&e,&file.epoch,sizeof e))return (Mounts){0,0};
    return (Mounts){file.root,file.home};
}
bool os_installed_login_records_v1(Epoch e,struct os_login_files_v1 *out){
    assert(!guard && !worker && frozen && c.version && !memcmp(&e,&file.epoch,sizeof e));
    ++records;
    if(mode==6)return false;
    *out=file;
    if(mode==7)stable=false;
    if(mode==8)out->root++;
    if(mode==9)out->home++;
    if(mode==10)out->epoch.view++;
    if(mode==11)out->ids[4]^=1;
    return true;
}
bool os_console_current_v1(const Identity *i,uint64_t t,const Identity *w) {
    return guard && t==proof.lease.terminal && check_init(i)&&check_logind(w);
}
bool os_process_boot_login_live_v1(const Identity *i,const Identity *w,uint64_t t){
    assert(!guard&&!worker); ++checks;
    return live && check_init(i)&&check_logind(w)&&t==proof.lease.terminal;
}
uint32_t os_console_input_state_v1(const Lease *l){
    assert(guard && worker && !memcmp(l,&proof.lease,sizeof *l));
    return prompts ? 2:1;
}
bool os_console_begin_v1(const Lease *l){
    assert(guard&&worker&&live&&!memcmp(l,&proof.lease,sizeof *l));
    ++prompts;return true;
}
bool os_console_quiesce_v1(const Lease *l){assert(guard&&!worker);isolated=true;return !memcmp(l,&proof.lease,sizeof *l);}
bool os_process_login_observe_v1(uint64_t session){assert(session==0&&!worker&&!guard);return true;}
bool os_scheduler_verifier_collect_v1(uint64_t id){(void)id;abort();}
bool os_thread_wake_v1(uint64_t id,const void*q,bool cancel){(void)id;(void)q;(void)cancel;abort();}
uint32_t os_thread_park_v1(void*q,uint64_t d){(void)q;(void)d;abort();}
uint64_t os_scheduler_verifier_start_v1(void){abort();}
uint64_t os_scheduler_verifier_current_v1(void){abort();}
bool os_console_claim_v1(const Capture*b){(void)b;abort();}
bool os_console_bound_v1(const Capture*b){(void)b;abort();}
bool os_console_commit_v1(const Capture*b){(void)b;abort();}
void os_console_cancel_v1(const Lease*l,uint64_t r){(void)l;(void)r;abort();}
uint32_t os_console_capture_v1(const Lease*l,uint64_t r,uint64_t d,uint8_t n[24]){(void)l;(void)r;(void)d;(void)n;abort();}
bool os_console_submit_v1(const Lease*l,uint64_t r){(void)l;(void)r;abort();}
bool os_console_login_random_v1(const Capture*b,uint8_t out[16]){(void)b;(void)out;abort();}
bool os_process_login_publish_v1(const struct os_login_claim_v1 *c0){(void)c0;abort();}
bool os_process_session_revoke_v1(uint64_t s){(void)s;abort();}
bool os_scheduler_shell_reserved_v1(uint64_t t,uint64_t s){(void)t;(void)s;abort();}
uint64_t os_scheduler_shell_tick_v1(uint64_t t,uint64_t s){(void)t;(void)s;abort();}
_Noreturn void os_panic(const char *s){fprintf(stderr,"panic: %s\n",s);abort();}
int main(int argc,char **argv){
    uint8_t receipt[512];assert(argc==3);
    mode=atoi(argv[2]);
    FILE* f=fopen(argv[1],"rb");assert(f);
    assert(fread(receipt,1,sizeof receipt,f)==sizeof receipt);
    assert(fread(&file,1,sizeof file,f)==sizeof file);
    assert(fgetc(f)==EOF);fclose(f);
    memcpy(os_installed_root_slot_v1,receipt+64,256);
    memcpy(os_installed_policy_pins_v1,receipt+320,160);
    if(mode>=1000&&mode<1512)receipt[mode-1000]^=64;
    if(mode>=2000&&mode<2304)((uint8_t*)&file)[96+mode-2000]^=1;
    if(mode==12)memset(receipt+8,0,8);
    if(mode==13)memcpy(receipt+16,receipt+8,8);
    if(mode==14)memset(receipt+16,255,8);
    if(mode==15)memset(receipt+24,0,8);
    if(mode==16)memset(receipt+32,0,8);
    if(mode==17)memset(receipt+40,0,8);
    if(mode==18)memset(receipt+480,0,32);
    if(mode==19)memset(receipt+320,0,32);
    if(mode==20)memcpy(receipt+352,receipt+320,32);
    if(mode==21){
        receipt[64+16]=6; memcpy(receipt+64+24,"v1.2.3",6);
        memcpy(os_installed_root_slot_v1,receipt+64,256);
    }
    bool reg=os_installed_dev_register_v1(mode==1?NULL:receipt);
    if((mode>=1&&mode<=5)||(mode>=12&&mode<=21)||
       (mode>=1000&&mode<1008)||(mode>=1048&&mode<1480)){
        assert(!reg && !records);return 0;
    }
    assert(reg);frozen=true;
    if(mode==22){assert(!os_installed_dev_register_v1(receipt));assert(!os_installed_dev_review_v1());return 0;}
    uint64_t key;memcpy(&key,receipt+16,8);
    memset(receipt,0,sizeof receipt);
    bool review=os_installed_dev_review_v1();
    if((mode>=6&&mode<=11)||(mode>=1024&&mode<1048)||(mode>=1480&&mode<1512)||mode>=2000){
        assert(!review&&records==1);return 0;
    }
    assert(review&&records==1);
    if(mode==23){assert(!os_installed_dev_review_v1());return 0;}
    Scope s={.init={.epoch=file.epoch,.actor={.pid=20,.task=21,.space=22,.principal=23,.uid=996,.gid=996},.generation=50},
        .root=file.root,.home=file.home,.terminal=70,.input=51,.output=52,.error=53};
    memcpy(s.init.actor.digest,os_installed_policy_pins_v1[2],32);
    memcpy(s.logind,os_installed_policy_pins_v1[3],32);
    memcpy(s.shell,os_installed_policy_pins_v1[0],32);
    if(mode==24)s.init.actor.uid=0;
    if(mode==25)s.init.actor.digest[3]^=1;
    if(mode==26)s.root++;
    if(mode==27)s.home++;
    if(mode==28)s.input=s.output;
    if(mode==29)s.terminal=0;
    if(mode==30)s.logind[16]^=1;
    if(mode==31)s.shell[16]^=1;
    if(mode==32)stable=false;
    guard=true;
    uint64_t hold=c.reserve(&s);
    if(mode>=24&&mode<=32){assert(!hold);return 0;}
    assert(key==hold&&c.current(&s,key,NULL));
    if(mode==33){assert(!c.current(&s,1,NULL)&&!c.current(&s,key,NULL));c.release(&s,key);return 0;}
    if(mode==34){assert(!c.reserve(&s));return 0;}
    Identity w={.epoch=file.epoch,.actor={.pid=30,.task=31,.space=32,.principal=33,.uid=999,.gid=999},.generation=90};
    memcpy(w.actor.digest,s.logind,32);
    if(mode==35)w.actor.uid=0;
    if(mode==36)w.actor.digest[3]^=1;
    if(mode==37)w.epoch.view++;
    if(mode==38)w.actor.task=21;
    bool linked=c.bind(&s,key,&w);
    if(mode>=35&&mode<=38){assert(!linked);return 0;}
    assert(linked&&c.current(&s,key,&w));
    proof=(Open){.lease={s.init,w,s.input,s.output,s.error,s.root,s.home,s.terminal},.key=key,.alias=72,.deadline=900,.serial=12};
    guard=false;assert(os_installed_login_probe_v1(&proof));
    guard=true;worker=true;
    if(mode==39){proof.alias=70;assert(!os_installed_login_ack_v1(&proof));return 0;}
    if(mode==40){tick=900;assert(!os_installed_login_ack_v1(&proof));return 0;}
    assert(!os_installed_login_capable_v1(&proof));
    assert(os_installed_login_ack_v1(&proof)&&!os_installed_login_ack_v1(&proof));
    assert(os_installed_login_capable_v1(&proof));
    if(mode==41){++proof.alias;assert(!os_installed_login_capable_v1(&proof));return 0;}
    assert(os_installed_login_worker_v1(&proof)&&!prompts);
    guard=worker=false;
    assert(os_installed_verifier_poll_v1(true)&&checks&&!prompts);
    guard=worker=true;assert(os_installed_login_worker_v1(&proof)&&!prompts);
    guard=worker=false;live=true;
    assert(os_installed_verifier_poll_v1(false));
    guard=worker=true;assert(os_installed_login_worker_v1(&proof)&&!prompts);
    if(mode==44)os_installed_dev_stop_v1();
    guard=worker=false;assert(os_installed_verifier_poll_v1(true));
    guard=worker=true;
    if(mode==45)os_installed_dev_stop_v1();
    if(mode==44||mode==45){assert(!os_installed_login_worker_v1(&proof)&&prompts==0);return 0;}
    assert(os_installed_login_worker_v1(&proof)&&prompts==1);
    if(mode==46){
        os_installed_dev_stop_v1();os_installed_dev_stop_v1();
        assert(!os_installed_login_worker_v1(&proof)&&prompts==1);
        guard=worker=false;assert(os_installed_verifier_poll_v1(true));
        guard=worker=true;assert(!os_installed_login_worker_v1(&proof)&&prompts==1);return 0;
    }
    assert(os_installed_login_worker_v1(&proof)&&prompts==1);
    guard=worker=false;assert(os_installed_login_drive_v1(&proof,1,170)==1);
    if(mode==42||mode==43){
        live=mode!=42;assert(os_installed_verifier_poll_v1(mode!=43));
        live=true;assert(os_installed_verifier_poll_v1(true));
        guard=worker=true;assert(!os_installed_login_worker_v1(&proof)&&prompts==1);return 0;
    }
    guard=true;
    struct os_login_claim_v1 claim={0};assert(!issuer.take(&claim));
    guard=false;assert(os_installed_login_drive_v1(&proof,3,170)==1&&isolated);
    guard=true;assert(c.current(&s,key,&w));
    c.detach(&s,key,&w);assert(c.current(&s,key,NULL));
    c.release(&s,key);assert(!c.current(&s,key,NULL));return 0;
}
