#include <assert.h>
#include <stdio.h>
#include <string.h>
#include <meridian/start_pack.h>
#include <os/native_abi.h>
#include "program.h"

typedef struct meridian_native_call_v1 Call;
typedef struct meridian_native_reply_v1 Reply;
typedef struct meridian_native_entry_v1 Entry;
typedef struct meridian_start_field_v1 Field;
typedef struct { Entry e; uint8_t b[4096]; } Record;
extern uint32_t mrd_args_v1(const Entry *, uint32_t);
static _Alignas(16) Record rec,child;
static const char *input, *child_env;
static unsigned pos, used, spawns, waits, closes, tests;
static char output[9000];
static size_t chunk;
static int reject_before_calls;
#define F(x) ((Field){(const uint8_t *)(x),sizeof(x)-1})
#define OK(x) ((Reply){0,x})

static Reply output_part(const Call *q)
{
    assert(q->c && q->c<=MERIDIAN_NATIVE_IO_BYTES_V1);
    if (q->a==3) return OK(q->c);
    assert(q->a==2 || q->a==54);
    size_t n=q->c<chunk?q->c:chunk;
    assert(n+used<sizeof output);
    memcpy(output+used,(const void *)(uintptr_t)q->b,n);
    used+=n;
    return OK(n);
}

Reply mrd_args_call_v1(const Call *q)
{
    assert(os_native_decode_v1(*q).status==0);
    switch ((uint32_t)q->selector) {
    case MERIDIAN_NATIVE_INFO_V1: return OK(15 | 1<<MERIDIAN_NATIVE_WRITE_V1);
    case MERIDIAN_NATIVE_PID_V1: return OK(55);
    case MERIDIAN_NATIVE_WRITE_V1: assert(q->a==54); return output_part(q);
    default: assert(0);
    }
    return OK(0);
}

Reply mrdsh_call_v1(const Call *q)
{
    assert(!reject_before_calls);
    assert(os_native_decode_v1(*q).status==0);
    switch ((uint32_t)q->selector) {
    case MERIDIAN_NATIVE_INFO_V1: return OK(0x1ffu);
    case MERIDIAN_NATIVE_PID_V1: return OK(42);
    case MERIDIAN_NATIVE_READ_V1:
        assert(q->a==1 && q->c==1);
        if (!input[pos]) return OK(0);
        *(uint8_t *)(uintptr_t)q->b=input[pos++];
        return OK(1);
    case MERIDIAN_NATIVE_WRITE_V1: return output_part(q);
    case MERIDIAN_NATIVE_SPAWN_V1: {
        assert(++spawns==1 && q->a==17 && child_env);
        const uint8_t *data=(const void *)(uintptr_t)q->b;
        const struct meridian_native_handles_v1 *h=(const void *)(uintptr_t)q->d;
        assert(h->output==2 && !(h->input|h->error|h->send|h->recv));
        struct meridian_start_result_v1 e=meridian_start_env_v1(data,q->c,(const uint8_t *)"X",1);
        assert(!e.status && e.length==strlen(child_env) && !memcmp(data+e.offset,child_env,e.length));
        struct os_native_binding_v1 b={55,100,0,{0,54,0,0,0}};
        struct os_native_prepared_v1 p=os_native_prepare_v1(b,data,q->c,(uint8_t *)&child,sizeof child);
        assert(!p.status && mrd_args_v1(&child.e,p.bytes)==0);
        return OK(55);
    }
    case MERIDIAN_NATIVE_WAIT_V1:
        assert(++waits==1 && spawns==1 && q->a==55 && q->b==UINT64_MAX);
        return OK(UINT64_C(1)<<32);
    case MERIDIAN_NATIVE_CLOSE_V1: assert(q->a==17); ++closes; return OK(0);
    default: assert(0);
    }
    return OK(0);
}

static void run(const char *line, const char *expect, unsigned code, const char *env, unsigned profile)
{
    Field args[]={F("mrdsh"), F("-i"), F("00000000000000000017")};
    Field values[]={F("EMPTY="), F("X=base=x"), F("X2=two"), F("_MiX3=ok")};
    struct meridian_start_pack_result_v1 p=meridian_start_pack_v1(rec.b,sizeof rec.b,args,profile,values,4);
    assert(!p.status);
    rec.e=(Entry){MERIDIAN_NATIVE_TAG_V1,64+p.size,100,42,{1,2,3,0,0}};
    input=line; child_env=env; spawns=waits=used=pos=closes=0;
    memset(output,0,sizeof output);
    uint32_t got=mrdsh_entry_v1(&rec.e,rec.e.bytes);
    if(got!=code || strcmp(output,expect)) {
        fprintf(stderr,"case %u got status %u, expected %u; output bytes %u expected %zu\n",tests+1,got,code,used,strlen(expect));
        assert(0);
    }
    assert(spawns==!!env && waits==!!env && closes==(profile==3));
    ++tests;
}

static void invalid_start(void)
{
    Field args[]={F("mrdsh")};
    Field values[]={F("X=example")};
    struct meridian_start_pack_result_v1 p=meridian_start_pack_v1(rec.b,sizeof rec.b,args,1,values,1);
    assert(!p.status);
    rec.e=(Entry){MERIDIAN_NATIVE_TAG_V1,64+p.size,100,42,{1,2,3,0,0}};
    rec.b[p.size-1]=0; /* Non-requested malformed env: reject the whole record. */
    reject_before_calls=1;
    assert(mrdsh_entry_v1(&rec.e,rec.e.bytes)==1);
    reject_before_calls=0;
    ++tests;
}

int main(void)
{
    const size_t chunks[]={1,7,256};
    for (unsigned i=0;i<3;++i) {
        chunk=chunks[i];
#ifdef MRD_INSTALLED_COMMAND
        run("env X\nenv EMPTY\nenv X2\nenv _MiX3\n","base=x\n\ntwo\nok\n",0,NULL,3);
        run("env EMPTY\n","\n",0,NULL,3);
        run("env x\n","",1,NULL,3);
        run("echo \"$X\"\necho before > file\n","base=x\n",1,NULL,3);
        run("mrdargs \"$X\"\n","base=x\n",0,"base=x",3);
        run("env XX\necho $?\n","1\n",0,NULL,3);
        run("env\nenv X X2\nenv 1X\nenv X-X\nenv ''\nenv X > file\n","",2,NULL,3);
        run("NAME=X\nenv \"$NAME\"\nX='one two'=ok\nenv X\nmrdargs \"$X\"\n",
            "base=x\none two=ok\none two=ok\n",0,"one two=ok",3);
        run("env X\nhistory\n","base=x\n",0,NULL,3);
        char line[4200], want[4100];
        snprintf(line,sizeof line,"X=%03900u\nenv X\n",0u);
        snprintf(want,sizeof want,"%03900u\n",0u);
        run(line,want,0,NULL,3);
        const char *key="A000000000000000000000000000000000000000000000000000000000000000";
        assert(strlen(key)==64);
        snprintf(line,sizeof line,"%s=ok\nenv %s\n",key,key);
        run(line,"ok\n",0,NULL,3);
        snprintf(line,sizeof line,"env %sX\n",key);
        run(line,"",2,NULL,3);
#else
        run("env X\n","",127,NULL,2);
#endif
    }
    invalid_start();
    printf("PASS ordinary env lookup/spawn cases=%u\n",tests);
}
