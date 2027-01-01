/* Only the user's mountd C logic runs as a host function. No deployment/credentials/guests. */
#define _POSIX_C_SOURCE 200809L
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <assert.h>
#include <stdint.h>
#include <os/installed_selection.h>
#include <os/scheduler.h>
#include <os/interrupts.h>
#include <os/module_services.h>
#include <os/native_abi.h>
#include <os/ipc.h>
#include <meridian/start_pack.h>
#include "src/kernel/installed_storage.h"
#include "service.h"
typedef struct os_storage_lease_v1 Lease;
typedef struct os_storage_request_v1 Request;
typedef struct os_storage_reply_v1 Reply;
typedef struct os_storage_actor_v1 Actor;
typedef struct os_storage_epoch_v1 Epoch;
typedef struct os_storage_source_v1 Source;
typedef struct mrd_storage_binding_v1 Binding;
typedef struct mrd_storage_observation_v1 Sample;
typedef struct meridian_native_call_v1 Call;
typedef struct meridian_native_reply_v1 Result;
typedef struct meridian_native_entry_v1 Entry;
extern void host_drive(const char *);
extern const uint8_t os_installed_root_slot_v1[256],os_installed_policy_pins_v1[5][32];
static unsigned held,serial,receipts,mode,layout,phase,notified,good,ready,received,stopped,perturbed,bound,reads;
static unsigned got_read=99,got_send=99,got_recv=99,delay,expected;
static uint64_t ticks=0x200000014,charged;
static unsigned commands[5],gpts[5],root[5],home[5],sector_total[5],runs[5];
static Lease lease;
static Request rq;
static Reply reply;
static Binding binding;
uint64_t os_ticks(void){return ticks;}
bool os_preempt_disable_v1(void){assert(held<2);++held;return true;}
bool os_preempt_enable_v1(void){assert(held);--held;return true;}
bool os_scheduler_service_context_v1(void){return !held;}
bool os_scheduler_process_live_v1(uint64_t task){assert(held==1);return task==201||task==202;}
bool os_thread_can_park_v1(void){return held==1;}
_Noreturn void os_panic(const char *s){fprintf(stderr,"panic %s\n",s);abort();}
void os_log(const char *s){fputs(s,stderr);}
void os_log_char(char c){fputc(c,stderr);}
void os_log_uint(uint64_t v){fprintf(stderr,"%llu",(unsigned long long)v);}
void os_installed_mount_sample_v1(uint8_t notice,bool valid){
    assert(!held&&(phase==1||phase==2)&&notice==2);++notified;good+=valid;
}
unsigned transfer_done(unsigned lba,unsigned n,unsigned char *data){
    assert(!held&&n>0&&n<=64&&phase<=4);
    unsigned k=++commands[phase];
    sector_total[phase]+=n;
    if(lba<34||lba>=131072-33)++gpts[phase];
    else if(lba>=2048&&lba<2048+16384)++root[phase];
    else if(layout==2&&lba>=20480&&lba<20480+16384)++home[phase];
    else abort();
    if(n==64)++runs[phase];
    if(!phase)return 0;
    if(phase==2||phase==3){
        charged+=delay;
        ticks+=charged/10000;
        charged%=10000;
    }
    if(phase==2&&k==1){
        if(mode==2||mode==4)ticks+=99;
        if(mode==3)ticks+=100;
    }
    if(phase==3&&k==1){
        if(mode==4)ticks+=1;
        if(mode==5)ticks+=100;
        if(mode==15)ticks+=99;
    }
    if(phase==2&&mode==8&&lba==131072-33&&!perturbed){++perturbed;data[511]^=1;}
    if(phase==2&&mode==19&&k==1){++perturbed;memset(&rq,0,sizeof rq);}
    if(phase==2&&mode==20&&k==1){++perturbed;rq.handle++;}
    if(phase==4&&mode==21&&k==1){++perturbed;ticks+=100;}
    if(phase==2&&mode==12&&k==1){++perturbed;lease.worker.space++;}
    if(phase==2&&mode==16&&k==1){++perturbed;return 1;}
    if(phase==2&&mode==17&&lba==131072-33&&gpts[2]==(layout==1?55:100)){++perturbed;return 1;}
    if(n==64&&!perturbed){
        if(phase==2&&mode==6){++perturbed;return 1;}
        if((phase==2&&mode==7&&lba<20480)||(phase==2&&mode==9&&lba>=20480)||
           (phase==3&&mode==10)||(phase==4&&mode==11)){++perturbed;data[32767]^=1;}
    }
    return 0;
}
static Lease live(uint32_t role){assert(held==1&&role==1);return lease;}
static Request pending(void){assert(held==1);return rq;}
static void finish(uint64_t id,const Reply *p){
    assert(held==1&&id==rq.serial&&p&&p->bytes<=184);
    if(p->status)assert(!p->bytes);
    for(unsigned i=p->bytes;i<184;i++)assert(!p->data[i]);
    reply=*p;++receipts;memset(&rq,0,sizeof rq);
}
static Actor actor(unsigned num,unsigned index){
    struct os_ipc_token_v1 p=os_ipc_register_v1();assert(!p.status&&p.token);
    Actor a={.pid=100+num,.task=200+num,.space=300+num,.principal=p.token,.uid=20+num,.gid=40+num};
    memcpy(a.digest,os_installed_policy_pins_v1[index],32);return a;
}
static Reply transact(bool parent,unsigned op,uint64_t h,uint32_t n,uint64_t end,const void *payload,unsigned step){
    assert(!held&&!rq.serial&&!phase);
    rq=(Request){.serial=++serial,.generation=lease.generation,.handle=h,.deadline=end,
      .current=parent?lease.init:lease.worker,.role=1,.op=op,.bytes=n};
    if(payload){assert(n<=8);memcpy(rq.data,payload,n);}
    const unsigned prior=receipts;
    phase=step;bool sent=os_boot_storage_step_v1();phase=0;
    if((mode==19||mode==20)&&step==2){
        assert(!sent&&!held&&receipts==prior&&perturbed==1);
        assert(mode==19?!rq.serial:(rq.serial==serial&&rq.handle==h+1));
        memset(&rq,0,sizeof rq);
        /* No broker finish. The host driver terminates the withdrawn request. */
        return (Reply){.status=MERIDIAN_NATIVE_CANCELLED_V1};
    }
    assert(!held&&receipts==prior+1);
    assert(sent==(reply.status!=14));
    return reply;
}
static struct os_process_start_v1 host_init(Epoch ep,const uint8_t *image,size_t n){
    uint8_t hash[32];assert(!held&&ep.view&&ep.inventory&&n<=65536&&os_installed_sha256_v1(image,n,hash));
    assert(!memcmp(hash,os_installed_policy_pins_v1[2],32));
    assert(os_preempt_disable_v1());assert(os_installed_storage_committed_v1(ep));assert(os_preempt_enable_v1());
    return (struct os_process_start_v1){.pid=101};
}
static bool host_child(Epoch ep,uint32_t role,const uint8_t *image,size_t n){
    uint8_t hash[32];assert(!held&&role==6&&ep.view&&ep.inventory&&n<=65536&&os_installed_sha256_v1(image,n,hash));
    assert(!memcmp(hash,os_installed_policy_pins_v1[4],32));
    return true;
}
Result mrd_storage_call_v1(const Call *c){
    unsigned op=(unsigned)c->selector;
    struct os_native_plan_v1 v=os_native_decode_v1(*c);
    assert(v.status==0&&v.operation==op&&v.subject==c->a);
    if(op==MERIDIAN_NATIVE_INFO_V1)return (Result){0,0x78f};
    if(op==MERIDIAN_NATIVE_PID_V1)return (Result){0,lease.worker.pid};
    if(op==MERIDIAN_NATIVE_TICKS_V1)return (Result){0,ticks};
    assert(op==7||op==8||op==9||op==10);
    assert(v.address==c->b&&v.bytes==c->c&&v.deadline==c->d);
    if(op==8){assert(c->a==lease.error);return (Result){0,c->c};}
    if(op==7&&c->c==sizeof(Binding)){
        assert(!bound++&&c->a==1&&c->d==ticks+100);
        Reply r=transact(false,0,0,0,0,NULL,1);assert(!r.status&&r.bytes==sizeof(Binding));
        memcpy(&binding,r.data,sizeof binding);memcpy((void *)(uintptr_t)c->b,r.data,r.bytes);
        return (Result){0,r.bytes};
    }
    if(op==10&&c->d){
        if(mode==11){assert(ready==1&&!received&&!os_installed_storage_epoch_v1().view);
            return (Result){MERIDIAN_NATIVE_CANCELLED_V1,0};}
        assert(ready==1&&received==1);
        Reply s=transact(true,9,lease.stop_send,7,0,"stop-v1",0);assert(!s.status&&s.bytes==7);
        ++stopped;
    }
    if(op==7){
        assert(c->d==ticks+100&&c->c==184&&c->a==1&&!reads);
        if(mode==1)ticks+=100;
    }
    Reply r=transact(false,op,c->a,c->c,c->d,op==9?(const void *)(uintptr_t)c->b:NULL,op==7?2:op==9?3:0);
    if(op==7){
        got_read=r.status;
        if(!r.status){
            Sample s;memcpy(&s,r.data,sizeof s);
            assert(r.bytes==184&&s.sequence==1&&s.tick==ticks&&s.layout==layout);
            assert(s.view==binding.view&&s.disk==7&&s.inventory==binding.inventory&&mrd_storage_matches_v1(&binding,&s));
            ++reads;
            if(mode==14)ticks+=100;
        }
    }
    if(op==9){
        got_send=r.status;
        if(!r.status){
            assert(r.bytes==8);++ready;
            Reply rr=transact(true,10,lease.ready_recv,64,0,NULL,4);
            got_recv=rr.status;
            if(mode==11){
                assert(rr.status==14&&!rr.bytes&&!os_installed_storage_epoch_v1().view);
                /* The supervisor actually failed; do not return a fake STOP or fake successful RECV. */
                return (Result){0,r.bytes};
            }
            assert(!rr.status&&rr.bytes==8&&!memcmp(rr.data,"ready-v1",8));++received;
        }
    }
    if(!r.status&&op!=9){assert(r.bytes<=c->c);memcpy((void *)(uintptr_t)c->b,r.data,r.bytes);}
    Result res={r.status,r.bytes};assert(os_native_reply_valid_v1(*c,res));return res;
}
static void ok(const char *err){if(err){fprintf(stderr,"failed: %s\n",err);abort();}}
int main(int argc,char **argv){
    assert(argc==3||argc==4);mode=atoi(argv[2]);if(argc>3)delay=atoi(argv[3]);assert(mode<=21&&delay<20000);
    const uint8_t *rec=os_installed_root_slot_v1;
    layout=rec[15];assert(layout==1||layout==2);host_drive(argv[1]);
    struct os_installed_expect_v1 e={.manifest_bytes=1680,.layout=layout};
    memcpy(e.manifest_sha256,rec+160,32);memcpy(&e.root,rec+192,32);memcpy(&e.home,rec+224,32);
    struct os_installed_candidates_v1 selected;
    ok(os_installed_discover_v1(&e,&selected));ok(os_storage_check_system_v1(rec,&selected));
    Source src={1,sizeof(Source),live,pending,finish};
    if(mode!=13)assert(os_installed_storage_source_v1(src));
    ok(os_storage_publish_v1(rec,&selected));
    struct os_installed_review_v1 review=os_boot_review_programs_v1();
    assert(review.checked==61&&review.elf==61&&review.paired==61);
    Epoch ep=os_installed_storage_epoch_v1();assert(ep.view&&ep.inventory);
    if(mode==13){
        assert(os_preempt_disable_v1());assert(!os_installed_storage_committed_v1(ep));assert(os_preempt_enable_v1());
        assert(!os_installed_borrow_init_v1(host_init).pid&&!os_boot_storage_step_v1()&&!receipts&&!notified);
        printf("PASS %c mode=13 no-issuer blocked before first READ\n",'A'+layout-1);return 0;
    }
    assert(os_installed_borrow_init_v1(host_init).pid==101);
    assert(os_installed_borrow_child_v1(ep,101,6,host_child));
    lease=(Lease){.generation=11,.epoch=ep,.init=actor(1,2),.worker=actor(2,4),.reader=1,.error=4,.ready_send=5,.stop_recv=6,.ready_recv=7,.stop_send=8,.role=1};
    _Alignas(16) struct {Entry e;uint8_t data[512];} entry={0};
    const char *name=mrd_storage_program_v1;
    const struct meridian_start_field_v1 arg={(const uint8_t*)name,strlen(name)};
    uint8_t block[128];struct meridian_start_pack_result_v1 p=meridian_start_pack_v1(block,sizeof block,&arg,1,NULL,0);
    assert(!p.status);
    struct os_native_binding_v1 ctx={.pid=lease.worker.pid,.tick_hz=100,.handles={0,0,lease.error,lease.ready_send,lease.stop_recv}};
    struct os_native_prepared_v1 b=os_native_prepare_v1(ctx,block,p.size,(uint8_t*)&entry,sizeof entry);
    assert(!b.status&&b.bytes==entry.e.bytes);
    unsigned code=mrd_storage_entry_v1(&entry.e,b.bytes);
    printf("RESULT %c mode=%u cost=%u code=%u bind/read/send/recv=%u/%u/%u/%u read_status=%u send_status=%u recv_status=%u good=%u/%u ready=%u received=%u stop=%u ticks=%llu GPT=%u ROOT=%u HOME=%u sectors=%u runs64=%u\n",
      'A'+layout-1,mode,delay,code,commands[1],commands[2],commands[3],commands[4],got_read,got_send,got_recv,good,notified,ready,received,stopped,(unsigned long long)(ticks-0x200000014),gpts[2],root[2],home[2],sector_total[2],runs[2]);
    fflush(stdout);
    assert(bound==1&&notified==(mode==1?1:2));
    if(mode==0||mode==2||mode==15||mode==21){
       if(mode==21)assert(ticks==0x200000014+100&&perturbed==1);
       assert(!code&&received==1&&ready==1&&stopped==1&&good==2&&reads==1);
       assert(gpts[2]==(layout==1?55:100)&&commands[1]==commands[2]&&commands[2]==commands[3]&&commands[3]==commands[4]);
       for(unsigned i=1;i<=4;++i){
           assert(commands[i]==(layout==1?95:170)&&gpts[i]==(layout==1?55:100)&&root[i]==(layout==1?40:43));
           assert(home[i]==(layout==1?0:27)&&sector_total[i]==(layout==1?1513:2532)&&runs[i]==(layout==1?8:11));
       }
    }else if(mode==1||mode==3){
       assert(code==6&&got_read==11&&!reads&&!ready&&!received&&commands[2]==(mode==1?0:commands[1]));
    }else if(mode==4||mode==5){
       assert(code==11&&got_send==11&&reads==1&&!ready&&!received&&commands[3]==commands[1]);
    }else if(mode==14){assert(code==6&&reads==1&&!ready&&!received&&!commands[3]);}
    else if(mode==11){assert(code==10&&reads==1&&ready==1&&received==0&&stopped==0&&got_recv==14&&perturbed==1);}
    else if(mode==19||mode==20){assert(code==10&&!reads&&!ready&&!received&&perturbed==1&&commands[2]==commands[1]);}
    else if(mode==12){assert(code==7&&got_read==6&&!ready&&!received&&perturbed==1);}
    else if(mode==10){assert(code==11&&got_send==14&&!ready&&!received&&perturbed==1&&!os_installed_storage_epoch_v1().view);}
    else if(mode==18){
       uint64_t spent=(uint64_t)commands[1]*delay;
       expected=spent>=1000000?6:2*spent>=1000000?11:0;
       assert(code==expected&&ready==(expected==0)&&received==ready&&stopped==ready);
       assert(commands[2]==commands[1]&&commands[3]==(expected==6?0:commands[1]));
       assert(got_read==(expected==6?11:0)&&got_send==(expected==6?99:expected==11?11:0));
    }else{assert(code==7&&!received&&!ready&&got_read==14&&perturbed==1&&!os_installed_storage_epoch_v1().view);}
    if(mode==19||mode==20)puts("broker_finish=0 host_cancel=1");
    puts("PASS");return 0;
}
