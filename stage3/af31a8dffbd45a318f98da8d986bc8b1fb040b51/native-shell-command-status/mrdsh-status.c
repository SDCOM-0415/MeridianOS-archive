/* Host-only mrdsh regression. Ordinary C entry and real parser, synthetic
 * synchronous replies. No guest, filesystem, terminal or login required. */
#include "program.h"
#include "shell.h"
#include "arguments.h"
#include <assert.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct meridian_native_reply_v1 Reply;
typedef struct meridian_native_call_v1 Call;
typedef struct meridian_start_field_v1 Field;
typedef struct msh_session_v1 Session;
typedef struct msh_stop_v1 Stop;
typedef struct meridian_native_entry_v1 Entry;
#define F(x) ((Field){(const uint8_t *)(x),strlen(x)})
#define OK(x) ((Reply){0,(x)})
#define ERR(x) ((Reply){(x),0})
enum {PID=7, IMAGE=17, STAGE=19, CHILD=23};
static _Alignas(16) struct { Entry head; uint8_t body[4096]; } entry;
static struct {
    const char *input, *arg;
    char out[9000], err[9000], tmp[9000];
    unsigned pos, calls, started, waits, closes, staged, finished, published;
    unsigned reason, code, fail_start, fail_wait, fail_write, fail_finish, fail_close;
    unsigned defer_wait, defer_close, short_max, reports, hidden, aborted, last;
    unsigned arg_envc, fail_open, expected_mode;
} t;
static unsigned count;
static Session s;

static void begin(const char *line, unsigned mode, unsigned nenv) {
    memset(&t,0,sizeof t);
    t.input=line; t.reason=MERIDIAN_NATIVE_EXITED_V1; t.short_max=7; t.arg_envc=nenv;
    Field args[]={F("mrdsh"),F("-i"),F("00000000000000000017")}, env[64]={{0}};
    char names[64][12];
    assert(mode<=2 && nenv<=64);
    for (unsigned i=0; i<nenv; ++i) {
        snprintf(names[i],sizeof names[i],"F%02u=v",i);
        env[i]=F(names[i]);
    }
    struct meridian_start_pack_result_v1 p=meridian_start_pack_v1(entry.body,4096,args,mode+1,env,nenv);
    assert(!p.status);
    entry.head=(Entry){MERIDIAN_NATIVE_TAG_V1,64+p.size,100,PID,{1,2,3,0,0}};
}

Reply mrdsh_call_v1(const Call *q) {
    assert(++t.calls<50000 && (q->selector>>32)==(MERIDIAN_NATIVE_TAG_V1>>32));
    switch ((uint32_t)q->selector) {
    case MERIDIAN_NATIVE_INFO_V1: return OK(0x1ffu);
    case MERIDIAN_NATIVE_PID_V1: return OK(PID);
    case MERIDIAN_NATIVE_READ_V1:
        assert(q->a==1 && q->c==1);
        if (!t.input[t.pos]) return OK(0);
        *(uint8_t *)(uintptr_t)q->b=(uint8_t)t.input[t.pos++];
        return OK(1);
    case MERIDIAN_NATIVE_WRITE_V1: {
        assert(q->a==2 || q->a==3 || q->a==STAGE);
        if (q->a==2 && t.fail_write) {t.fail_write=0;return ERR(MERIDIAN_NATIVE_IO_V1);}
        char *d=q->a==2?t.out:q->a==3?t.err:t.tmp;
        size_t n=q->c<t.short_max?q->c:t.short_max, off=strlen(d);
        assert(q->c>0 && q->c<=MERIDIAN_NATIVE_IO_BYTES_V1 && n+off<sizeof t.out);
        memcpy(d+off,(void *)(uintptr_t)q->b,n);
        return OK(n);
    }
    case MERIDIAN_NATIVE_SPAWN_V1: {
        assert(q->a==IMAGE && ++t.started==1);
        const uint8_t *pack=(const uint8_t *)(uintptr_t)q->b;
        const struct meridian_native_handles_v1 *h=(void *)(uintptr_t)q->d;
        assert(h && !h->send && !h->recv);
        struct meridian_start_result_v1 a=meridian_start_arg_v1(pack,q->c,0);
        assert(!a.status && a.envc==t.arg_envc && a.argc==(t.arg?2:1));
        assert(a.length==7 && !memcmp(pack+a.offset,"mrdargs",7));
        if (t.arg) {
            a=meridian_start_arg_v1(pack,q->c,1);
            assert(!a.status && a.length==strlen(t.arg) && !memcmp(pack+a.offset,t.arg,a.length));
        }
        if (t.fail_start) return ERR(MERIDIAN_NATIVE_UNAVAILABLE_V1);
        return OK(CHILD);
    }
    case MERIDIAN_NATIVE_CLOSE_V1:
        assert(q->a==IMAGE); ++t.closes;
        if (t.defer_close && t.closes==1) return ERR(MERIDIAN_NATIVE_RETRY_V1);
        if (t.fail_close) return ERR(MERIDIAN_NATIVE_HANDLE_V1);
        return OK(0);
    case MERIDIAN_NATIVE_WAIT_V1:
        assert(q->a==CHILD && q->b==MERIDIAN_NATIVE_FOREVER_V1 && t.started==1);
        ++t.waits;
        if (t.defer_wait && t.waits==1) return ERR(MERIDIAN_NATIVE_RETRY_V1);
        if (t.defer_wait && t.waits==2) return ERR(MERIDIAN_NATIVE_CANCELLED_V1);
        if (t.fail_wait) return ERR(MERIDIAN_NATIVE_CHILD_V1);
        return OK(((uint64_t)t.reason<<32)|t.code);
    default: assert(!"unexpected native request"); return ERR(MERIDIAN_NATIVE_UNKNOWN_V1);
    }
}

static void check(unsigned code,const char *want) {
    uint32_t got=mrdsh_entry_v1(&entry.head,entry.head.bytes);
    if (got!=code || strcmp(want,t.out)) {
        fprintf(stderr,"case %u expected=%u:%.80s got=%u:%.80s err=%.160s\n",count+1,code,want,got,t.out,t.err);
        abort();
    }
    ++count;
}

static Reply adapter(void *ctx,Call q) {(void)ctx;return mrdsh_call_v1(&q);}
static Reply image(void *ctx,const uint8_t *name,size_t n) {
    (void)ctx;
    if (n==7 && !memcmp(name,"mrdargs",7)) return OK(IMAGE);
    return ERR(MERIDIAN_NATIVE_IMAGE_V1);
}
static Reply stage(void *ctx,const uint8_t *name,size_t n,uint32_t mode) {
    (void)ctx;
    assert(mode==t.expected_mode && n==3 && !memcmp(name,"log",n));
    ++t.staged;
    if (t.fail_open) return ERR(MERIDIAN_NATIVE_IO_V1);
    return OK(STAGE);
}
static uint64_t finish(void *ctx,uint64_t handle,int publish) {
    (void)ctx;
    assert(handle==STAGE && t.staged>t.finished);
    ++t.finished;
    if (publish) ++t.published; else ++t.aborted;
    return t.fail_finish?MERIDIAN_NATIVE_IO_V1:0;
}
static uint64_t echo_mode(void *ctx,uint64_t h,int on) {
    (void)ctx; assert(h==1);
    t.hidden=!on;
    return 0;
}
static void report(void *ctx,uint64_t h,const struct msh_command_v1 *c) {
    (void)ctx; assert(h==3);++t.reports;t.last=c->code;
}
static void full(const char *line,unsigned nenv) {
    begin(line,1,nenv);
    const struct msh_ops_v1 ops={NULL,adapter,image,stage,finish,echo_mode,report};
    assert(msh_start_v1(&s,&ops,&entry.head,entry.head.bytes));
}
static void done(uint32_t result,const char *out) {
    Stop end=msh_run_v1(&s,65536);
    if ((end.reason!=MSH_EOF_V1 && end.reason!=MSH_EXIT_V1) || end.code!=result || strcmp(out,t.out)) {
        fprintf(stderr,"adapter case %u got %u/%u output=%.60s, expected %u/%.60s\n",count+1,end.reason,end.code,t.out,result,out);
        abort();
    }
    ++count;
}

#ifdef OLD
int main(void) {
    begin("echo $?\n",1,0); check(2,"");assert(strstr(t.err,"syntax error"));
    begin("unknown\n # comment\nexit\n",1,0);check(127,"");
    full("mrdargs\nexit\n",0);t.code=UINT32_MAX;done(UINT32_MAX,"");
    printf("BASELINE %u: echo $? syntax error; bare exit retains full u32\n",count);
    return 0;
}
#else
static void ordinary(unsigned mode) {
#define CASE(input,expected,code) do {begin((input),mode,0);check((code),(expected));} while (0)
    CASE("echo $?\nexit\n","0\n",0);
    CASE("unknown\n  \r\n\t# comment '$? <<bad\n#>\n echo $?\necho $?\n","127\n0\n",0);
    CASE("unknown\n#end","",127);
    CASE("unknown\nexit $?\nignored\n","",127);
    CASE("unknown\nsaved=$?\necho $saved:$?\nexit $saved\n","127:0\n",127);
    CASE("unknown\n\necho $?\"$?\"-$?0:$??x $?$?\n","127127-1270:127?x 127127\n",0);
    CASE("unknown\necho '$?' \"$?\" \\$? \"\\$?\" $$? $$$?\n","$? 127 $? $? $? $127\n",0);
    CASE("X='$? > log ; text'\nunknown\necho $X\n","$? > log ; text\n",0);
    CASE("echo ok # note\necho '#'\necho \\#\necho $$?\n","ok # note\n#\n#\n$?\n",0);
    CASE("X='#'\n$X\necho $?\n","127\n",0);
    CASE("'#'\necho $?\n","127\n",0);
    CASE("\\#\necho $?\n","127\n",0);
    CASE("unknown\necho $""{?}\necho $?\n","2\n",0);
    CASE("echo $?\t> $?\necho $?\necho $? >> log#suffix\necho $?\n","2\n2\n",0);
    CASE("echo ok > log\necho $?\n","1\n",0);
    CASE("echo ok >> log\necho $?\n","1\n",0);
    CASE("echo on\necho $?\n","1\n",0);
    CASE("exit 4294967296\necho $?\n","2\n",0);
    CASE("#\001\necho $?\n","2\n",0);
    CASE("unknown\recho\necho $?\n","2\n",0);
    CASE("unknown\necho $?","127\n",0);
    CASE("unknown\n# echo bad >> log\nexit","",127);
    CASE("echo hi\necho $?\n","hi\n0\n",0);
    begin("echo abc\necho $?\n",mode,0);t.fail_write=1;check(0,"1\n");
    begin("unknown\nX=$?\necho $?\n",mode,64);check(0,"2\n");
    begin("unknown\necho $? $F00 $F63\n",mode,64);check(0,"127 v v\n");
    char line[4300], expected[4300];
    snprintf(line,sizeof line,"echo %0*u$?\n",4079,0);
    snprintf(expected,sizeof expected,"%0*u\n",4080,0);
    begin(line,mode,0);t.short_max=1;check(0,expected);
    snprintf(line,sizeof line,"echo %0*u$?\necho $?\n",4080,0);
    CASE(line,"2\n",0);
    snprintf(line,sizeof line,"unknown\n#%0*u\necho $?\n",4095,0);
    CASE(line,"127\n",0);
    snprintf(line,sizeof line,"unknown\n#%0*u\necho $?\n",4096,0);
    CASE(line,"2\n",0);
    if (mode) {
        CASE("unknown\n# comment\necho $?\nhistory\n","127\n1  echo $?\n",0);
        CASE("edit -\n# literal $?\n:out\necho $?\n","# literal $?\n0\n",0);
        CASE("unknown\nhide=$?\n echo $hide\nhistory\n","127\n",0);
        assert(strstr(t.err,"mrdsh> "));
    }
#undef CASE
}
static void callbacks(void) {
    full("unknown\nmrdargs $?\n# next\nexit $?\n",64);t.arg="127";t.code=UINT32_MAX;
    t.defer_close=1;t.defer_wait=1;
    Stop stop=msh_run_v1(&s,65536);
    assert(stop.reason==MSH_CLOSE_PENDING_V1 && stop.code==127 && stop.detail==MERIDIAN_NATIVE_RETRY_V1);
    unsigned saved_pos=t.pos;
    for(unsigned i=0;i<2;++i) {
        stop=msh_run_v1(&s,0);
        assert(stop.reason==MSH_WAIT_PENDING_V1 && stop.code==127 && t.pos==saved_pos);
    }
    stop=msh_run_v1(&s,0);
    assert(stop.reason==MSH_SLICE_V1 && stop.code==UINT32_MAX && t.pos==saved_pos);
    done(UINT32_MAX,"");assert(t.reports==3 && t.waits==3 && t.closes==2 && t.started==1);
    full("mrdargs\necho $?\n",0);t.fail_wait=1;done(0,"125\n");
    full("mrdargs\necho $?\n",0);t.fail_start=1;done(0,"126\n");assert(t.waits==0);
    full("mrdargs\necho $?\n",0);t.fail_close=1;done(0,"1\n");
    full("mrdargs\necho $?\n",0);t.code=73;t.fail_close=1;done(0,"73\n");
    full("mrdargs\necho $?\n",0);t.reason=2;done(0,"125\n");
    full("mrdargs\necho $?\n",0);t.reason=3;done(0,"130\n");
    full("echo off\nunknown\necho $?\necho on\nhistory\n",0);done(0,"127\n");assert(!t.hidden);
    full("echo $? > $?\necho $? >> #\necho $? > log #\necho $?\n",0);done(0,"2\n");assert(!t.staged);
    for (unsigned mode=1;mode<=2;mode++) {
        const char *cmd=mode==1?"unknown\necho $? > log\necho $?\n":"unknown\necho $? >> log\necho $?\n";
        full(cmd,0);t.expected_mode=mode;done(0,"0\n");assert(!strcmp(t.tmp,"127\n") && t.finished==1 && t.published==1);
        full(cmd,0);t.expected_mode=mode;t.fail_finish=1;done(0,"1\n");assert(t.finished==1);
        full(cmd,0);t.expected_mode=mode;t.fail_open=1;done(0,"1\n");assert(t.staged==1 && !t.finished);
    }
    full("mrdargs > log\necho $?\n",0);t.code=UINT32_MAX;t.expected_mode=1;done(0,"4294967295\n");assert(t.aborted==1);
    uint32_t special[]={0,1,9,10,11,99,100,125,126,127,130,255,256,65535,65536,1000000000,INT32_MAX,UINT32_C(0x80000001),UINT32_MAX-1,UINT32_MAX};
    uint32_t seed=25000;
    for(unsigned i=0;i<148;i++) {
        seed=1664525u*seed+1013904223u;
        uint32_t code=i<sizeof special/sizeof *special?special[i]:seed;
        char want[96];snprintf(want,sizeof want,"%"PRIu32":%"PRIu32"/0\n",code,code);
        full("mrdargs\n\t # wait\nx=$?:$?\necho $x/$?\n",0);
        t.code=code;done(0,want);
        full("mrdargs\nexit $?",0);t.code=code;done(code,"");
    }
    char line[5000], expected[5000];
    for(unsigned repeats=408;repeats<=410;repeats++) {
        strcpy(line,"mrdargs\necho ");expected[0]=0;
        for(unsigned i=0;i<repeats;i++) {strcat(line,"$?");strcat(expected,"4294967295");}
        strcat(line,"\necho $?\n");strcat(expected,"\n0\n");
        full(line,0);t.code=UINT32_MAX;done(0,repeats==408?expected:"2\n");
    }
}
static void sdk(void) {
    struct example_args_workspace_v1 ws;
    const char *lines[]={"$?","\"$?\"","'$?'","$$?","# literal","> log","> /log"};
    unsigned status[]={2,2,0,0,0,2,0};
    for(unsigned i=0;i<sizeof status/sizeof *status;i++) {
        struct example_args_result_v1 r=example_args_v1((const uint8_t*)lines[i],strlen(lines[i]),NULL,0,&ws);
        assert(r.status==status[i]);
        if (i==4) {
            struct meridian_start_result_v1 a=meridian_start_arg_v1(ws.block,r.size,0);
            assert(!a.status && a.argc==2 && a.length==1 && ws.block[a.offset]=='#');
        }
        ++count;
    }
}
int main(void) {
    ordinary(0);ordinary(1);
    unsigned ordinary_count=count;
    callbacks();
    unsigned full_count=count-ordinary_count;
    sdk();
    unsigned sdk_count=count-full_count-ordinary_count;
#ifdef MRD_INSTALLED_COMMAND
    begin("mrdargs\necho $?\n",2,0);t.code=UINT32_MAX;t.defer_wait=1;check(0,"4294967295\n");assert(t.waits==3 && t.started==1 && t.closes==1);
    begin("mrdargs\nexit $?\n",2,0);t.code=UINT32_C(0x80000001);check(UINT32_C(0x80000001),"");
    begin("mrdargs\necho $?\n",2,0);t.fail_start=1;check(0,"126\n");assert(!t.waits);
    begin("mrdargs\necho $?\n",2,0);t.reason=3;check(0,"130\n");
    begin("unknown\nmrdargs $?\necho $?\n",2,0);t.arg="127";t.code=37;check(0,"37\n");
    begin("mrdargs\necho $?\n",1,0);check(0,"127\n");assert(!t.started);
#endif
    printf("PASS entry=%u callback=%u sdk=%u fixed=%u total=%u\n",ordinary_count,full_count,sdk_count,count-ordinary_count-full_count-sdk_count,count);
    return 0;
}
#endif
