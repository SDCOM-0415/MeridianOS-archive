/* Host-only memory transport for the real parser, loop and one-shot front end.
 * No real files, PTYs, program selection, IPC, service or hardware calls. */
#include "program.h"
#include "shell.h"
#include <assert.h>
#include <stdio.h>
#include <string.h>

typedef struct meridian_native_reply_v1 Reply;
typedef struct meridian_native_call_v1 Call;
typedef struct meridian_native_entry_v1 Entry;
typedef struct msh_stop_v1 Stop;
enum { IN=1, OUT, ERR, STAGE };
enum { GOOD, READ_STOP, WRITE_STOP };
static _Alignas(16) struct { Entry h; uint8_t payload[64]; } start;
static struct msh_session_v1 s;
static struct test {
    const char *input;
    size_t at, limit, stop, nw, ne;
    unsigned mode, sent, staged, finished, commit, reports, writes, max;
    Reply fault;
    struct msh_command_v1 result;
    char output[2048], errors[128];
} f;
static unsigned reads, bad_reads, changed_read, writes, bad_writes, changed_write,
                abandoned, programs, good, uptime;

static void fresh(const char *in) {
    memset(&f,0,sizeof f);
    f.input=in; f.limit=2;
}
static Reply call(void *ctx, Call q) {
    assert(ctx==&f && q.selector==(MERIDIAN_NATIVE_TAG_V1|(uint32_t)q.selector));
    if (q.selector==(MERIDIAN_NATIVE_TAG_V1|MERIDIAN_NATIVE_INFO_V1)) return (Reply){0,8191};
    if (q.selector==(MERIDIAN_NATIVE_TAG_V1|MERIDIAN_NATIVE_PID_V1)) return (Reply){0,19};
#ifdef MRD_INSTALLED_MONOTONIC
    if (q.selector==(MERIDIAN_NATIVE_TAG_V1|MERIDIAN_NATIVE_MONOTONIC_NS_V1)) return (Reply){0,0};
#endif
    uint8_t *buf=(uint8_t *)(uintptr_t)q.b;
    assert(buf);
    if ((uint32_t)q.selector==MERIDIAN_NATIVE_READ_V1) {
        assert(q.a==IN && q.c==1 && q.d==UINT64_MAX);
        if (f.mode==READ_STOP && f.at==f.stop && !f.sent) { ++f.sent; return f.fault; }
        if (!f.input[f.at]) return (Reply){0,0};
        *buf=(uint8_t)f.input[f.at++]; return (Reply){0,1};
    }
    assert((uint32_t)q.selector==MERIDIAN_NATIVE_WRITE_V1 && q.c>=1 && q.c<=256);
    size_t n=q.c;
    if (q.a==ERR) {
        assert(q.d==0);
        if (n>3) n=3;
        assert(f.ne+n<sizeof f.errors);
        memcpy(f.errors+f.ne,buf,n); f.ne+=n;
    } else {
        assert(q.a==(f.staged?STAGE:OUT) && q.d==UINT64_MAX && !f.finished);
        ++f.writes;
        if (n>f.max) f.max=n;
        if (f.mode==WRITE_STOP && f.nw==f.stop) {
            assert(!f.sent); ++f.sent; return f.fault;
        }
        assert(f.mode!=WRITE_STOP || !f.sent);
        if (n>f.limit) n=f.limit;
        assert(f.nw+n<sizeof f.output);
        memcpy(f.output+f.nw,buf,n); f.nw+=n;
    }
    return (Reply){0,n};
}
Reply mrdsh_call_v1(const Call *q) { return call(&f,*q); }
static void report(void *ctx, uint64_t h, const struct msh_command_v1 *cmd) {
    assert(ctx==&f && h==ERR);
    f.result=*cmd; ++f.reports;
}
static Reply stage(void *ctx,const uint8_t *name,size_t n,uint32_t mode) {
    assert(ctx==&f && !f.staged && n==1 && name[0]=='x' && mode==MSH_REPLACE_V1);
    ++f.staged; return (Reply){0,STAGE};
}
static uint64_t finish(void *ctx,uint64_t h,int publish) {
    assert(ctx==&f && f.staged==1 && h==STAGE && !f.finished);
    ++f.finished; f.commit=publish; return 0;
}
static Reply no_image(void *ctx,const uint8_t *name,size_t n) {
    (void)ctx;(void)name;(void)n; assert(0); return (Reply){3,0};
}
static uint64_t no_echo(void *ctx,uint64_t h,int on) {
    (void)ctx;(void)h;(void)on; assert(0); return 3;
}
static void begin(void) {
    const struct msh_ops_v1 ops={&f,call,no_image,stage,finish,no_echo,report};
    assert(msh_start_v1(&s,&ops,&start.h,start.h.bytes));
}
static void read_case(Reply r, int legal) {
    fresh("echo >\necho abc"); begin();
    f.mode=READ_STOP; f.stop=strlen("echo >\necho a"); f.fault=r;
    Stop t=msh_run_v1(&s,64);
    assert(t.reason==MSH_INPUT_V1 && t.code==2 && f.at==f.stop && f.sent==1 &&
           f.reports==1 && f.nw==0 && s.used==6 && !s.eof && !memcmp(s.line,"echo a",6));
    uint64_t detail=legal?r.status:MERIDIAN_NATIVE_INVALID_V1;
    changed_read+=t.detail!=detail;
    assert(t.detail==(PRIOR && r.status?r.status:detail));
    t=msh_run_v1(&s,0);
    assert(t.reason==MSH_SLICE_V1 && t.code==2 && s.used==6 && f.at==f.stop);
    t=msh_run_v1(&s,64);
    assert(t.reason==MSH_EOF_V1 && !t.code && f.reports==2 && !strcmp(f.output,"abc\n"));
    ++reads; bad_reads+=!legal;
    fresh("echo abc\n"); f.mode=READ_STOP; f.fault=r;
    assert(mrdsh_entry_v1(&start.h,start.h.bytes)==125 && !f.nw && !f.at && f.sent==1);
    assert(!strcmp(f.errors,"mrdsh: input failed\n")); ++programs;
}
static void write_case(Reply r, int legal) {
    for (unsigned staged=0;staged<=1;++staged) for (unsigned at=0;at<=2;at+=2) {
        fresh(staged?"echo abc > x\n":"echo abc\n"); begin();
        f.mode=WRITE_STOP; f.stop=at; f.fault=r;
        Stop t=msh_run_v1(&s,64);
        unsigned actual=PRIOR||legal?1:125;
        int ordinary=PRIOR?r.status!=0:legal;
        assert(t.reason==MSH_EOF_V1 && t.code==actual && f.sent==1 && f.reports==1 &&
               f.result.code==actual && f.result.problem==(ordinary?MSH_WRITE_V1:MSH_PROTOCOL_V1) &&
               f.result.detail==(ordinary?r.status:0) && f.staged==staged && f.finished==staged &&
               !f.commit && f.nw==at && f.writes==at/2+1 && !memcmp(f.output,"ab",at));
        changed_write+=t.code!=(legal?1u:125u);
        ++writes; bad_writes+=!legal; abandoned+=staged;
    }
    fresh("echo abc\n"); f.mode=WRITE_STOP; f.fault=r;
    assert(mrdsh_entry_v1(&start.h,start.h.bytes)==(PRIOR||legal?1u:125u));
    assert(!f.nw && f.sent==1 && f.writes==1);
    assert(!strcmp(f.errors,(PRIOR?r.status!=0:legal)?"mrdsh: output failed\n":"mrdsh: invalid operation result\n"));
    ++programs;
}
static void ordinary(void) {
    const unsigned lengths[]={1,2,63,64,65,127,128,255,256,257,512,513,1024};
    const unsigned step[]={1,2,63,64,65,255,256};
    for (unsigned i=0;i<sizeof lengths/sizeof *lengths;++i)
    for (unsigned j=0;j<sizeof step/sizeof *step;++j)
    for (unsigned k=0;k<3;++k) {
        unsigned len=lengths[i];
        char in[1100]="echo ";
        for(unsigned z=0;z<len-1;++z) in[5+z]=(char)('a'+z%26);
        strcpy(in+5+len-1,k==0?"":k==1?"\n":"\r\n");
        fresh(in); begin(); f.limit=step[j];
        Stop t;
        do { t=msh_run_v1(&s,7); } while(t.reason==MSH_SLICE_V1);
        assert(t.reason==MSH_EOF_V1 && !t.code && f.reports==1 && !f.result.problem &&
               f.nw==len && f.max==(len>256?256:len) && !memcmp(f.output,in+5,len-1) &&
               f.output[len-1]=='\n'); ++good;
    }
    fresh(""); begin(); Stop t=msh_run_v1(&s,1);
    assert(t.reason==MSH_EOF_V1 && !t.code && !f.writes && !f.reports); ++good;
    fresh("echo abc > x\n"); begin(); t=msh_run_v1(&s,64);
    assert(t.reason==MSH_EOF_V1 && !t.code && f.staged==1 && f.finished==1 &&
           f.commit==1 && !strcmp(f.output,"abc\n")); ++good;
#ifdef MRD_INSTALLED_MONOTONIC
    for (unsigned i=0;i<3;++i) {
        fresh("uptime\n");
        if(i) { f.mode=WRITE_STOP; f.fault=(Reply){0,i==1?0:9}; }
        assert(mrdsh_entry_v1(&start.h,start.h.bytes)==(i?(PRIOR?1u:125u):0u));
        if (i) assert(f.sent==1 && !f.nw && !strcmp(f.errors,"mrdsh: invalid operation result\n"));
        else assert(!strcmp(f.output,"0:00:00\n") && !f.ne && f.writes==4);
        ++uptime;
    }
#endif
}
int main(void) {
    struct meridian_start_field_v1 arg={(const uint8_t *)"mrdsh",5};
    struct meridian_start_pack_result_v1 p=meridian_start_pack_v1(start.payload,sizeof start.payload,&arg,1,NULL,0);
    assert(!p.status);
    start.h=(Entry){MERIDIAN_NATIVE_TAG_V1,64+p.size,100,19,{IN,OUT,ERR,0,0}};
    const uint64_t vals[]={0,1,5,UINT64_C(1)<<32,UINT64_MAX};
    for (unsigned j=0;j<=19;++j) for(unsigned k=0;k<5;++k) {
        Reply r={j==19?UINT64_MAX:j==18?(UINT64_C(1)<<32)|13:j,vals[k]};
        int legal=r.status>=1 && r.status<=16 && !r.value;
        if(r.status || r.value>1) read_case(r,legal);
        if(r.status || r.value!=1) write_case(r,legal);
    }
    ordinary();
    printf("read=%u malformed=%u mismatches=%u write=%u malformed=%u mismatches=%u "
           "abandon=%u entry=%u normal=%u uptime=%u OK\n",reads,bad_reads,changed_read,
           writes,bad_writes,changed_write,abandoned,programs,good,uptime);
    assert(reads==98 && writes==396 && programs==197 && good==275);
    assert(changed_read==(PRIOR?75u:0u) && changed_write==(PRIOR?332u:0u));
}
