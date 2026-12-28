/* Positive host fixture for the actual fixed Shell. No guest, login,
 * credentials, staging provider or real file. Retain a synthetic writer
 * until the production front end either finishes successfully or exits. */
#include <assert.h>
#include <stdio.h>
#include <string.h>
#include <meridian/start_pack.h>
#include <os/native_abi.h>
#include "program.h"

typedef struct meridian_native_call_v1 Call;
typedef struct meridian_native_reply_v1 Reply;
typedef struct meridian_native_entry_v1 Entry;
typedef struct meridian_native_handles_v1 Handles;
typedef struct meridian_start_field_v1 Field;
#define F(s) ((Field){(const uint8_t *)(s), sizeof(s)-1})
#define OK(x) ((Reply){0,x})
#define ERR(x) ((Reply){x,0})

static _Alignas(16) struct { Entry e; uint8_t b[4096]; } rec;
static const char *input;
static unsigned pos, prints, diag, child, spawns, consumed, waits, local_waits, closes;
static unsigned staged, commits, aborts, replied, home;
static unsigned mode, cases;
enum { NORMAL, ONCE, TWICE, TWICE_CANCEL, CANCEL, TERMINAL, MALFORMED };
enum { IMAGE=17, SEND=31, RECV=32, WRITER=47 };

static Reply dispatch(const Call *q)
{
    switch ((uint32_t)q->selector) {
    case MERIDIAN_NATIVE_INFO_V1: return OK(0x1ffu | (home ? 0x600u : 0));
    case MERIDIAN_NATIVE_PID_V1: return OK(42);
    case MERIDIAN_NATIVE_READ_V1:
        assert(q->a==1 && q->c==1 && (!child || consumed==spawns));
        if (!input[pos]) return OK(0);
        *(uint8_t *)(uintptr_t)q->b=input[pos++];
        return OK(1);
    case MERIDIAN_NATIVE_WRITE_V1: {
        assert(q->c && q->c<=256);
        if(q->a==2) ++prints;
        else {
            assert(q->a==3);
            if(q->c==sizeof("mrdsh: child unavailable\n")-1 &&
               !memcmp((const void *)(uintptr_t)q->b,"mrdsh: child unavailable\n",q->c)) ++diag;
        }
        return OK(q->c);
    }
    case MERIDIAN_NATIVE_SPAWN_V1: {
        assert(q->a==IMAGE && consumed==spawns);
        const Handles *h=(const void *)(uintptr_t)q->d;
        assert(h->output==(home?WRITER:2) && !(h->input|h->recv|h->send|h->error));
        local_waits=0;
        if(home) assert(staged==spawns+1 && commits==spawns);
        ++spawns;
        child=100+spawns;
        return OK(child);
    }
    case MERIDIAN_NATIVE_WAIT_V1: {
        assert(q->a==child && q->b==UINT64_MAX && consumed+1==spawns);
        unsigned w=++local_waits; ++waits;
        if(mode==TWICE_CANCEL && w==2) return ERR(MERIDIAN_NATIVE_CANCELLED_V1);
        if(mode==CANCEL && w<=3) return ERR(MERIDIAN_NATIVE_CANCELLED_V1);
        if((mode==ONCE && w==1) || (mode==TWICE && w<=2) ||
           (mode==TWICE_CANCEL && (w==1 || w==3))) return ERR(MERIDIAN_NATIVE_RETRY_V1);
        if(mode==TERMINAL) return ERR(MERIDIAN_NATIVE_TIMEOUT_V1);
        if(mode==MALFORMED) return (Reply){MERIDIAN_NATIVE_RETRY_V1,1};
        ++consumed;
        return OK(UINT64_C(1)<<32);
    }
    case MERIDIAN_NATIVE_CLOSE_V1:
        assert(q->a==IMAGE && consumed==spawns);
        ++closes; return OK(0);
    case MERIDIAN_NATIVE_SEND_V1: {
        assert(home && q->a==SEND && q->c==56 && !replied);
        const uint8_t *p=(const void *)(uintptr_t)q->b;
        assert(!memcmp(p,"MHO1",4));
        replied=p[4];
        if(replied==1) {
            assert(p[5]==3 && !memcmp(p+24,"log",3));
            ++staged;
        } else if(replied==4) {
            assert(consumed==spawns && consumed==staged);
            ++commits;
        } else { ++aborts; assert(0); }
        return OK(56);
    }
    case MERIDIAN_NATIVE_RECV_V1: {
        assert(home && replied && q->a==RECV && q->c==64 && !q->d);
        uint64_t d[]={UINT64_C(0x314f484d),replied==1?WRITER:0,staged+commits};
        memcpy((void *)(uintptr_t)q->b,d,sizeof d);
        replied=0;
        return OK(sizeof d);
    }
    default: assert(0);
    }
    return OK(0);
}

Reply mrdsh_call_v1(const Call *q)
{
    assert(!os_native_decode_v1(*q).status);
    Reply r=dispatch(q);
    assert(os_native_reply_valid_v1(*q,r)==!(mode==MALFORMED && (uint32_t)q->selector==MERIDIAN_NATIVE_WAIT_V1));
    return r;
}

static void run(unsigned pattern, unsigned use_home, unsigned two, unsigned expected_waits, int fail)
{
    static const char ordinary[2][48] = {
        "mrdargs x\necho next\n", "mrdargs x\nmrdargs y\necho next\n"
    };
    static const char output[2][56] = {
        "mrdargs x > log\necho next\n", "mrdargs x > log\nmrdargs y > log\necho next\n"
    };
    mode=pattern; home=use_home;
    input=home?output[two]:ordinary[two];
    pos=prints=diag=child=spawns=consumed=waits=local_waits=closes=staged=commits=aborts=replied=0;
    Field args[]={F("mrdsh"),F("-i"),F("00000000000000000017")};
    struct meridian_start_pack_result_v1 p=meridian_start_pack_v1(rec.b,sizeof rec.b,args,3,NULL,0);
    assert(!p.status);
    rec.e=(Entry){MERIDIAN_NATIVE_TAG_V1,64+p.size,100,42,{1,2,3,home?SEND:0,home?RECV:0}};
    assert(mrdsh_entry_v1(&rec.e,rec.e.bytes)==(uint32_t)(fail?125:0));
    assert(waits==expected_waits && spawns==(fail?1u:1u+two) && diag==(unsigned)fail);
    assert(consumed==(fail?0:spawns) && prints==(unsigned)!fail && closes==(unsigned)!fail);
    assert(!aborts && !replied && staged==(home?spawns:0) && commits==(home?consumed:0));
    if(fail) assert(input[pos]=='e');
    ++cases;
}
int main(void)
{
    for(unsigned h=0;h<=1;++h) {
#ifndef MRD_INSTALLED_OUTPUT
        if(h) break;
#endif
        run(NORMAL,h,0,1,0);
        run(ONCE,h,0,2,0);
        run(ONCE,h,1,4,0);
#ifdef LEGACY
        run(TWICE,h,0,3,0);
        run(TWICE_CANCEL,h,0,4,0);
#else
        run(TWICE,h,0,2,1);
        run(TWICE_CANCEL,h,0,3,1);
#endif
        run(CANCEL,h,0,4,0);
        run(TERMINAL,h,0,1,1);
        run(MALFORMED,h,0,1,1);
    }
    printf("PASS pending/wait ordinary front end cases=%u\n",cases);
}
