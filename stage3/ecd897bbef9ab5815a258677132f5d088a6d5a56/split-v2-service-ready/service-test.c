#include "service.h"
#include "split_frame.h"
#include <meridian/start_pack.h>
#include <assert.h>
#include <stdio.h>
#include <string.h>

#define N(op) MERIDIAN_NATIVE_##op##_V1
#define BIT(op) (UINT64_C(1) << N(op))
enum { uBind, uSample, uRenew, uNone };
enum { STOP_V1 = 1, STOP_V2 = 2, WRONG_STOP = 3 };
struct Step { uint32_t op; uint64_t status, ret, end; unsigned payload; };
static struct Step steps[32];
static unsigned taken, count, sends, reads, total;
static const uint64_t CAPS = BIT(INFO)|BIT(PID)|BIT(TICKS)|BIT(EXIT)|BIT(READ)|BIT(SEND)|BIT(RECV);
static uint8_t bind_frame[176], first_frame[184], renew_frame[184];
uint32_t mrd_split_storage_entry_v2(const struct meridian_native_entry_v1 *, uint32_t);

static void add(unsigned op, uint64_t status, uint64_t ret, uint64_t end, unsigned payload)
{
    assert(count < sizeof steps / sizeof steps[0]);
    steps[count++] = (struct Step){op,status,ret,end,payload};
}
static void value(unsigned op, uint64_t ret){ add(op,0,ret,0,uNone); }
static void tick(uint64_t t){ value(N(TICKS),t); }
static void polling(void){ add(N(RECV),N(AGAIN),0,0,0); }
static void binding_prefix(void){ value(N(INFO),CAPS|BIT(WRITE)); value(N(PID),55); tick(100); }
static void bound(void){ binding_prefix(); add(N(READ),0,176,110,uBind); tick(101); }
static void observe_prefix(void){ bound(); polling(); tick(102); }
static void first_read(void){ observe_prefix(); add(N(READ),0,184,112,uSample); }
static void ready_prefix(void){ first_read(); polling(); tick(104); }
static void ready(void){ ready_prefix(); value(N(SEND),8); }
static void recurring(void){ ready(); add(N(RECV),N(TIMEOUT),0,114,0); polling(); tick(114); }

struct meridian_native_reply_v1 mrd_split_storage_call_v2(const struct meridian_native_call_v1 *c)
{
    assert(taken < count);
    const struct Step s=steps[taken++];
    assert(c->selector == (MERIDIAN_NATIVE_TAG_V1|s.op));
    if (s.op == N(READ)) {
        ++reads;
        assert(c->a==1 && c->b && c->d==s.end);
        size_t width=s.payload==uBind?sizeof bind_frame:sizeof first_frame;
        assert(c->c==width);
        const uint8_t *data=s.payload==uBind?bind_frame:s.payload==uRenew?renew_frame:first_frame;
        if (!s.status) memcpy((void *)(uintptr_t)c->b,data,s.ret>width?width:s.ret);
    } else if (s.op == N(RECV)) {
        assert(c->a==9 && c->b && c->c==64 && c->d==s.end);
        if (s.payload) {
            const char *text=s.payload==STOP_V2?"stop-v2":s.payload==STOP_V1?"stop-v1":"STOP-v2";
            memcpy((void *)(uintptr_t)c->b,text,7);
        }
    } else if (s.op == N(SEND)) {
        ++sends;
        assert(c->a==8 && c->b && c->c==8 && !c->d);
        assert(!memcmp((const void *)(uintptr_t)c->b,"ready-v2",8));
    } else {
        assert(s.op==N(INFO) || s.op==N(PID) || s.op==N(TICKS));
        assert(!c->a && !c->b && !c->c && !c->d);
    }
    return (struct meridian_native_reply_v1){s.status,s.ret};
}

struct Aligned {
    _Alignas(16) struct meridian_native_entry_v1 e;
    uint8_t args[100];
};
static const char *path(void)
{
    return MRD_STORAGE_SPLIT_ROLE_V2==1?"/sbin/mountd-split-v2":"/sbin/deviced-split-v2";
}
static struct Aligned record(unsigned mode)
{
    const char *name=mode==1?"/sbin/mountd":path();
    const struct meridian_start_field_v1 arg={(const uint8_t *)name,strlen(name)};
    const struct meridian_start_field_v1 env={(const uint8_t *)"A=x",3};
    struct Aligned r={0};
    const struct meridian_start_pack_result_v1 p=
        meridian_start_pack_v1(r.args,sizeof r.args,&arg,1,&env,mode==2?1:0);
    assert(!p.status);
    r.e=(struct meridian_native_entry_v1){MERIDIAN_NATIVE_TAG_V1,64+p.size,10,55,{0,0,7,8,9}};
    if(mode==3)r.e.handles.send=1;
    if(mode==4)r.e.handles.input=44;
    if(mode==5)r.e.handles.recv=7;
    if(mode==6)r.e.tick_hz=0;
    return r;
}
static void expect(unsigned status, unsigned nreads, unsigned nsend, unsigned mode)
{
    struct Aligned r=record(mode);
    const uint32_t got=mrd_split_storage_entry_v2(&r.e,r.e.bytes);
    if(got!=status)fprintf(stderr,"case=%u got=%u expected=%u\n",total,got,status);
    assert(got==status && taken==count && reads==nreads && sends==nsend);
    taken=count=reads=sends=0;
    ++total;
}
static void load(uint8_t *dst,size_t width,const char *suffix)
{
    char name[40]; snprintf(name,sizeof name,"%d-%s.bin",MRD_STORAGE_SPLIT_ROLE_V2,suffix);
    FILE *f=fopen(name,"rb"); assert(f);
    assert(fread(dst,1,width,f)==width && fgetc(f)==EOF && !fclose(f));
}
int main(void)
{
    load(bind_frame,sizeof bind_frame,"bind");
    load(first_frame,sizeof first_frame,"first");
    load(renew_frame,sizeof renew_frame,"renew");
    assert(mrd_split_storage_entry_v2(NULL,0)==MRD_STORAGE_ENTRY);
    struct Aligned r=record(0);
    assert(mrd_split_storage_entry_v2((const struct meridian_native_entry_v1 *)((const uint8_t *)&r+1),
                                       r.e.bytes)==MRD_STORAGE_ENTRY);
    assert(mrd_split_storage_entry_v2(&r.e,r.e.bytes-1)==MRD_STORAGE_ENTRY);
    assert(count==taken && !reads && !sends);
    total+=3;
    expect(MRD_STORAGE_ENTRY,0,0,1);
    expect(MRD_STORAGE_ENTRY,0,0,2);
    expect(MRD_STORAGE_CHANNELS,0,0,3);
    expect(MRD_STORAGE_CHANNELS,0,0,4);
    expect(MRD_STORAGE_CHANNELS,0,0,5);
    expect(MRD_STORAGE_ENTRY,0,0,6);
    value(N(INFO),CAPS^BIT(READ));expect(MRD_STORAGE_ABI,0,0,0);
    value(N(INFO),CAPS|BIT(SPAWN)|BIT(WAIT));expect(MRD_STORAGE_ABI,0,0,0);
    value(N(INFO),CAPS);value(N(PID),56);expect(MRD_STORAGE_IDENTITY,0,0,0);
    value(N(INFO),CAPS);value(N(PID),55);tick(UINT64_MAX-10);expect(MRD_STORAGE_CLOCK,0,0,0);
    for (unsigned i=0;i<176;++i) {
        binding_prefix(); add(N(READ),0,i,110,uBind);expect(MRD_STORAGE_PROVIDER,1,0,0);
    }
    for (unsigned i=0;i<184;++i) {
        observe_prefix();add(N(READ),0,i,112,uSample);expect(MRD_STORAGE_IO,2,0,0);
    }
    binding_prefix();add(N(READ),0,177,110,uBind);expect(MRD_STORAGE_PROVIDER,1,0,0);
    binding_prefix();add(N(READ),N(CLOSED),0,110,uBind);expect(MRD_STORAGE_PROVIDER,1,0,0);
    binding_prefix();add(N(READ),N(AGAIN),0,110,uBind);expect(MRD_STORAGE_PROVIDER,1,0,0);
    binding_prefix();add(N(READ),N(CANCELLED),0,110,uBind);expect(MRD_STORAGE_CANCELLED,1,0,0);
    binding_prefix();add(N(READ),N(TIMEOUT),0,110,uBind);expect(MRD_STORAGE_CLOCK,1,0,0);
    binding_prefix();add(N(READ),0,176,110,uBind);tick(110);expect(MRD_STORAGE_CLOCK,1,0,0);
    bind_frame[0]=1;bound();expect(MRD_STORAGE_PROVIDER,1,0,0);bind_frame[0]=2;
    bind_frame[4]=3-MRD_STORAGE_SPLIT_ROLE_V2;bound();expect(MRD_STORAGE_PROVIDER,1,0,0);bind_frame[4]=MRD_STORAGE_SPLIT_ROLE_V2;
    bind_frame[168]=10;bound();expect(MRD_STORAGE_PROVIDER,1,0,0);bind_frame[168]=9;
    bound();add(N(RECV),0,7,0,STOP_V2);expect(MRD_STORAGE_CANCELLED,1,0,0);
    bound();add(N(RECV),0,7,0,STOP_V1);expect(MRD_STORAGE_CONTROL,1,0,0);
    bound();add(N(RECV),N(TIMEOUT),0,0,0);expect(MRD_STORAGE_CONTROL,1,0,0);
    observe_prefix();add(N(READ),N(TIMEOUT),0,112,uSample);expect(MRD_STORAGE_CLOCK,2,0,0);
    observe_prefix();add(N(READ),N(CLOSED),0,112,uSample);expect(MRD_STORAGE_IO,2,0,0);
    observe_prefix();add(N(READ),N(RETRY),0,112,uSample);expect(MRD_STORAGE_IO,2,0,0);
    first_read();add(N(RECV),0,7,0,STOP_V2);expect(MRD_STORAGE_CANCELLED,2,0,0);
    first_read();add(N(RECV),0,7,0,WRONG_STOP);expect(MRD_STORAGE_CONTROL,2,0,0);
    first_read();polling();tick(112);expect(MRD_STORAGE_CLOCK,2,0,0);
    first_read();polling();tick(101);expect(MRD_STORAGE_CLOCK,2,0,0);
    first_frame[152]=2;ready_prefix();expect(MRD_STORAGE_CHANGED,2,0,0);first_frame[152]=1;
    first_frame[160]=101;ready_prefix();expect(MRD_STORAGE_CHANGED,2,0,0);first_frame[160]=103;
    first_frame[160]=105;ready_prefix();expect(MRD_STORAGE_CHANGED,2,0,0);first_frame[160]=103;
    first_frame[169]=0;ready_prefix();expect(MRD_STORAGE_CHANGED,2,0,0);first_frame[169]=2;
    first_frame[112]^=1;ready_prefix();expect(MRD_STORAGE_CHANGED,2,0,0);first_frame[112]^=1;
    ready_prefix();add(N(SEND),N(AGAIN),0,0,0);expect(MRD_STORAGE_SEND,2,1,0);
    ready_prefix();value(N(SEND),7);expect(MRD_STORAGE_SEND,2,1,0);
    ready();add(N(RECV),0,7,114,STOP_V2);expect(MRD_STORAGE_STOPPED,2,1,0);
    ready();add(N(RECV),0,7,114,STOP_V1);expect(MRD_STORAGE_CONTROL,2,1,0);
    ready();add(N(RECV),N(AGAIN),0,114,0);expect(MRD_STORAGE_CONTROL,2,1,0);
    ready();add(N(RECV),N(TIMEOUT),0,114,0);polling();tick(113);expect(MRD_STORAGE_CLOCK,2,1,0);
    recurring();add(N(READ),N(CLOSED),0,124,uRenew);add(N(RECV),0,7,0,STOP_V2);expect(MRD_STORAGE_STOPPED,3,1,0);
    recurring();add(N(READ),N(CLOSED),0,124,uRenew);polling();expect(MRD_STORAGE_IO,3,1,0);
    recurring();add(N(READ),N(CLOSED),0,124,uRenew);add(N(RECV),0,7,0,STOP_V1);expect(MRD_STORAGE_IO,3,1,0);
    recurring();add(N(READ),0,184,124,uSample);polling();tick(116);expect(MRD_STORAGE_CHANGED,3,1,0);
    recurring();add(N(READ),0,184,124,uRenew);polling();tick(116);add(N(RECV),0,7,126,STOP_V2);
    expect(MRD_STORAGE_STOPPED,3,1,0);
    printf("role=%u verified %u exact native-call scenarios\n",MRD_STORAGE_SPLIT_ROLE_V2,total);
}
