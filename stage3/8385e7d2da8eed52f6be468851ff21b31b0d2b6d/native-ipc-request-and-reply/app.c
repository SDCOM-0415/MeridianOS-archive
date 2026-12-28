/* Host C routines and Rust parser/codec. All call responses and local
 * numbers below are synthetic. No trap, scheduler, kernel session, disk or
 * user program entry point is executed on the target. */
#include <assert.h>
#include <stdio.h>
#include <string.h>
#include <os/native_abi.h>
#include <meridian/start_pack.h>
#include "program.h"

typedef struct meridian_native_call_v1 Call;
typedef struct meridian_native_reply_v1 Reply;
typedef struct meridian_native_entry_v1 Entry;
typedef struct meridian_native_handles_v1 Handles;
typedef struct meridian_start_field_v1 Field;
typedef struct { Entry h; uint8_t body[4096]; } Record;
extern uint32_t mrd_args_v1(const Entry *, uint32_t);
#define F(x) ((Field){(const uint8_t *)(x),sizeof(x)-1})
#define OK(n) ((Reply){0,(n)})
#define ERR(s) ((Reply){(s),0})
enum { PID=10, INPUT=1, OUT=2, ERR_OUT=3, IMAGE=17, DELEGATE=18, INBOX=19, CHILD_OUT=45 };
enum { NORMAL, DEFER_WAIT, OUTPUT_ERROR, NO_SEND, SEND_AGAIN, SEND_CLOSED, CLOSE_ERROR,
       SEND_SHORT, EMPTY_BEFORE, EXTRA, MSG_SHORT, MSG_LONG, MSG_WRONG, TAIL_AGAIN,
       TAIL_BAD_CLOSED, UNAVAILABLE, SPAWN_ERROR, EXPECT_NO_MAIL, EXPECT_NO_COMMAND };
static _Alignas(16) Record parent,child;
static struct {
    const char *input;
    size_t pos,chunk,used;
    char out[8192];
    unsigned mode,starts,waits,polls,sends,closes,parent_closes,deliveries,closed;
    unsigned child_code,bytes,lines;
    uint64_t cid,send,receipt;
    int pending,waiting,child_closed;
} t;
static unsigned cases,reqs,spawns,receipts,drains,close_calls;
static void record(const Call *q,Reply r,int app,int invalid)
{
    assert(os_native_reply_valid_v1(*q,r)==!invalid);
    struct os_native_plan_v1 p=os_native_decode_v1(*q);
    assert(!p.status);
    /* Normalize process-local buffer VAs, retain every other field. */
    uint64_t row[]={app,p.operation,p.subject,p.deadline,p.bytes,p.direction,r.status,r.value};
    assert(fwrite(row,sizeof row,1,stdout)==1);
    ++reqs;
}

static Reply args(const Call *q)
{
    switch((uint32_t)q->selector) {
    case MERIDIAN_NATIVE_INFO_V1:
        return OK(15u | (1u<<MERIDIAN_NATIVE_WRITE_V1) | (1u<<MERIDIAN_NATIVE_CLOSE_V1) |
           (t.send && t.mode!=NO_SEND ? (1u<<MERIDIAN_NATIVE_SEND_V1) : 0));
    case MERIDIAN_NATIVE_PID_V1: return OK(t.cid);
    case MERIDIAN_NATIVE_WRITE_V1: {
        assert(q->a==CHILD_OUT && q->d==UINT64_MAX && !t.pending);
        if (t.mode==OUTPUT_ERROR) return ERR(MERIDIAN_NATIVE_IO_V1);
        size_t n=q->c<t.chunk?q->c:t.chunk;
        assert(n && n+t.used<sizeof t.out);
        memcpy(t.out+t.used,(const void *)(uintptr_t)q->b,n);
        t.bytes+=n;
        t.used+=n;
        return OK(n);
    }
    case MERIDIAN_NATIVE_SEND_V1:
        assert(t.send && q->a==t.send && q->c==8 && !q->d && !t.pending && !t.child_closed);
        ++t.sends;
        memcpy(&t.receipt,(const void *)(uintptr_t)q->b,8);
        assert(t.receipt==(UINT64_C(0x3141524d) | ((uint64_t)t.lines<<32) | ((uint64_t)t.bytes<<48)));
        if (t.mode==SEND_AGAIN) return ERR(MERIDIAN_NATIVE_AGAIN_V1);
        if (t.mode==SEND_CLOSED) return ERR(MERIDIAN_NATIVE_CLOSED_V1);
        if (t.mode==SEND_SHORT) return OK(7);
        t.pending=1;
        return OK(8);
    case MERIDIAN_NATIVE_CLOSE_V1:
        assert(t.send && q->a==t.send && t.pending && !t.child_closed);
        ++t.closes;
        if (t.mode==CLOSE_ERROR) return ERR(MERIDIAN_NATIVE_HANDLE_V1);
        t.child_closed=1;
        return OK(0);
    default: assert(0); return ERR(MERIDIAN_NATIVE_UNKNOWN_V1);
    }
}

Reply mrd_args_call_v1(const Call *q)
{
    assert(t.waiting && !os_native_decode_v1(*q).status);
    Reply r=args(q);
    record(q,r,1,t.mode==SEND_SHORT && (uint32_t)q->selector==MERIDIAN_NATIVE_SEND_V1);
    return r;
}

static Reply shell(const Call *q)
{
    switch((uint32_t)q->selector) {
    case MERIDIAN_NATIVE_INFO_V1:
        return OK(0x1ffu | (t.mode==UNAVAILABLE || t.mode>=EXPECT_NO_MAIL ? 0u : 1u<<MERIDIAN_NATIVE_RECV_V1));
    case MERIDIAN_NATIVE_PID_V1: return OK(PID);
    case MERIDIAN_NATIVE_READ_V1:
        assert(!t.waiting && q->a==INPUT && q->c==1 && q->d==UINT64_MAX);
        if (!t.input[t.pos]) return OK(0);
        *(uint8_t *)(uintptr_t)q->b=t.input[t.pos++];
        return OK(1);
    case MERIDIAN_NATIVE_WRITE_V1:
        assert(q->a==ERR_OUT && q->d==0);
        assert(fwrite((void *)(uintptr_t)q->b,q->c,1,stdout)==1);
        return OK(q->c);
    case MERIDIAN_NATIVE_SPAWN_V1: {
        assert(q->a==IMAGE && !t.waiting && !t.pending);
        const Handles *h=(const Handles *)(uintptr_t)q->d;
        const uint8_t *p=(const uint8_t *)(uintptr_t)q->b;
        assert(h->output==OUT && !h->input && !h->error && !h->recv);
        struct meridian_start_result_v1 name=meridian_start_arg_v1(p,q->c,0);
        assert(!name.status);
        int mail=name.length==11 && !memcmp(p+name.offset,"mrdargs-ipc",11);
        assert(h->send==(mail?DELEGATE:0));
        ++t.starts;
        if (t.mode==SPAWN_ERROR) return ERR(MERIDIAN_NATIVE_UNAVAILABLE_V1);
        t.waiting=1;
        t.cid=100+t.starts;
        t.send=mail?200+t.starts:0;
        t.bytes=0;
        t.lines=name.argc-1;
        t.child_closed=0;
        struct os_native_binding_v1 b={t.cid,100,0,{0,CHILD_OUT,0,t.send,0}};
        struct os_native_prepared_v1 ready=os_native_prepare_v1(b,p,q->c,(uint8_t *)&child,sizeof child);
        assert(!ready.status);
        t.child_code=mrd_args_v1(&child.h,ready.bytes);
        return OK(t.cid);
    }
    case MERIDIAN_NATIVE_WAIT_V1:
        assert(t.waiting && q->a==t.cid && q->b==UINT64_MAX);
        ++t.waits;
        if (t.mode==DEFER_WAIT && t.waits==1) return ERR(MERIDIAN_NATIVE_CANCELLED_V1);
        if (t.mode==DEFER_WAIT && t.waits==2) return ERR(MERIDIAN_NATIVE_RETRY_V1);
        t.waiting=0;
        return OK((UINT64_C(1)<<32)|t.child_code);
    case MERIDIAN_NATIVE_RECV_V1: {
        assert(q->a==INBOX && q->c==64 && !q->d && !t.waiting && t.send);
        ++t.polls;
        if (t.mode==EMPTY_BEFORE) t.pending=0;
        if (t.pending || t.mode==EXTRA) {
            uint64_t data=t.receipt+(t.mode==MSG_WRONG);
            size_t count=t.mode==MSG_SHORT?7:t.mode==MSG_LONG?64:8;
            uint8_t value[64]={0};
            memcpy(value,&data,8);
            memcpy((void *)(uintptr_t)q->b,value,count);
            t.pending=0;
            ++t.deliveries;
            return OK(count);
        }
        if (t.mode==TAIL_AGAIN) return ERR(MERIDIAN_NATIVE_AGAIN_V1);
        if (t.mode==TAIL_BAD_CLOSED) return (Reply){MERIDIAN_NATIVE_CLOSED_V1,1};
        ++t.closed;
        return ERR(MERIDIAN_NATIVE_CLOSED_V1);
    }
    case MERIDIAN_NATIVE_CLOSE_V1:
        assert(!t.waiting);
        if (t.mode<EXPECT_NO_MAIL && t.parent_closes<2)
            assert(q->a==(t.parent_closes?INBOX:DELEGATE));
        else assert(q->a==IMAGE);
        ++t.parent_closes;
        return OK(0);
    default: assert(0);return ERR(MERIDIAN_NATIVE_UNKNOWN_V1);
    }
}

Reply mrdsh_call_v1(const Call *q)
{
    assert(!os_native_decode_v1(*q).status);
    Reply r=shell(q);
    record(q,r,0,t.mode==TAIL_BAD_CLOSED && r.status==MERIDIAN_NATIVE_CLOSED_V1);
    return r;
}

static void run(const char *input,const char *expected,unsigned mode,unsigned code,size_t chunk)
{
    memset(&t,0,sizeof t);
    t.mode=mode; t.input=input; t.chunk=chunk;
    Field argv[]={F("mrdsh"),F("-i"),F("00000000000000000017"),
                  F("00000000000000000018"),F("00000000000000000019")};
    unsigned argc=mode==EXPECT_NO_COMMAND?2:mode==EXPECT_NO_MAIL?3:5;
    struct meridian_start_pack_result_v1 p=meridian_start_pack_v1(parent.body,sizeof parent.body,argv,argc,NULL,0);
    assert(!p.status);
    parent.h=(Entry){MERIDIAN_NATIVE_TAG_V1,64+p.size,100,PID,{INPUT,OUT,ERR_OUT,0,0}};
    uint32_t status=mrdsh_entry_v1(&parent.h,parent.h.bytes);
    assert(status==code && !strcmp(expected,t.out) && !t.waiting && !t.pending);
    assert(fwrite(t.out,1,t.used,stdout)==t.used);
    assert(fwrite(&status,sizeof status,1,stdout)==1);
    ++cases; spawns+=t.starts; receipts+=t.sends; drains+=t.closed; close_calls+=t.parent_closes+t.closes;
}

int main(void)
{
    size_t chunks[]={1,7,64,256};
    for (unsigned i=0;i<4;++i) {
        size_t n=chunks[i];
        run("mrdargs-ipc one 'two words' ''\nexit\n","one\ntwo words\n\n",NORMAL,0,n);
        assert(t.starts==1 && t.waits==1 && t.sends==1 && t.closes==1 && t.polls==2 &&
               t.closed==1 && t.parent_closes==3);
        run("mrdargs-ipc\nexit\n","",DEFER_WAIT,0,n);
        assert(t.starts==1 && t.waits==3 && t.sends==1 && t.closes==1 && t.polls==2);
        run("mrdargs-ipc first\nmrdargs stdout\nmrdargs-ipc last\n","first\nstdout\nlast\n",NORMAL,0,n);
        assert(t.starts==3 && t.waits==3 && t.sends==2 && t.closes==2 && t.polls==4 && t.closed==2);
        run("mrdargs plain\n","plain\n",NORMAL,0,n);
        assert(t.starts==1 && !t.sends && !t.polls && !t.closes);
        run("mrdargs-ipc x > z\n","",NORMAL,126,n); assert(!t.starts);
        run("mrdargs-ipc x\n","",EXPECT_NO_MAIL,126,n); assert(!t.starts && !t.sends && !t.polls);
        run("mrdargs-ipc x\n","",EXPECT_NO_COMMAND,126,n); assert(!t.starts && !t.sends && !t.polls);
        run("mrdargs-ipc x\n","",UNAVAILABLE,125,n); assert(!t.starts && !t.pos);
        run("mrdargs-ipc x\n","",SPAWN_ERROR,126,n); assert(t.starts==1 && !t.sends && !t.waits);
        run("mrdargs-ipc x\n","",NO_SEND,125,n); assert(!t.sends && !t.closes && t.polls==1);
        run("mrdargs-ipc x\n","",OUTPUT_ERROR,1,n); assert(!t.sends && !t.closes && t.polls==1);
        for (unsigned mode=SEND_AGAIN; mode<=TAIL_BAD_CLOSED; ++mode) {
            run("mrdargs-ipc x\n","x\n",mode,125,n);
            assert(t.starts==1 && t.waits==1 && t.sends==1 && t.polls<=2);
            assert(t.closes==(mode!=SEND_AGAIN && mode!=SEND_CLOSED && mode!=SEND_SHORT));
        }
        char line[4096],want[4096];
        strcpy(line,"mrdargs-ipc");
        for (unsigned j=0;j<63;++j) strcat(line," x");
        strcat(line,"\n");
        memset(want,0,sizeof want);
        for (unsigned j=0;j<63;++j) strcat(want,"x\n");
        run(line,want,NORMAL,0,n); assert(t.lines==63 && t.bytes==126 && t.sends==1 && t.polls==2);
        snprintf(line,sizeof line,"mrdargs-ipc %04000u\n",0u);
        snprintf(want,sizeof want,"%04000u\n",0u);
        run(line,want,NORMAL,0,n); assert(t.lines==1 && t.bytes==4001 && t.sends==1 && t.polls==2);
    }
    fprintf(stderr,"PASS apps cases=%u requests=%u spawns=%u sends=%u closed=%u closes=%u\n",
            cases,reqs,spawns,receipts,drains,close_calls);
    return 0;
}
