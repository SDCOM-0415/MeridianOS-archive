/* Host-only production parser, front end, SDK and optional clock leaf.
 * No hardware gate, target ELF, credentials, filesystem or real mailbox. */
#include "program.h"
#include "shell.h"
#include <assert.h>
#include <inttypes.h>
#include <stdbool.h>
#include <stdio.h>
#include <string.h>
typedef struct meridian_native_reply_v1 Reply;
typedef struct meridian_native_call_v1 Call;
typedef struct meridian_native_entry_v1 Entry;
typedef struct meridian_start_field_v1 Field;
enum { INPUT=10, OUTPUT, ERROR, CONTROL, RECEIPT, WRITER };
#define NS UINT64_C(1000000000)
#define BIT(op) (UINT64_C(1) << MERIDIAN_NATIVE_##op##_V1)
#define AVAILABLE (UINT64_C(0x1fff) | (UINT64_C(1)<<63))
enum { SHORT_OK, STOP, ZERO, EXCESS, PARTIAL };
static unsigned checks, real_checks, samples, transactions;
static struct fixture {
    const char *input;
    Reply info, sample;
    unsigned info_queries, time_queries, labels, writes;
    unsigned short_limit, write_mode;
    bool clock_source, pair;
    unsigned seq, pending, stage, finish, broker_failure;
    char out[512], err[1024], file[256];
} f;
static uint64_t ticks;
uint64_t os_clock_counter_v1(void) { return ticks; }
extern bool os_clock_start_v1(uint32_t, uint32_t);
extern Reply sample_now(void);

static void append(char *buf, size_t capacity, const void *data, size_t n) {
    size_t at = strlen(buf);
    assert(n && n < capacity - at);
    memcpy(buf+at, data, n);
    buf[at+n] = 0;
}

Reply mrdsh_call_v1(const Call *q) {
    const uint8_t *p = (const uint8_t *)(uintptr_t)q->b;
    unsigned op = (uint32_t)q->selector;
    assert(q->selector == (MERIDIAN_NATIVE_TAG_V1 | op));
    if (op == MERIDIAN_NATIVE_INFO_V1 || op == MERIDIAN_NATIVE_PID_V1 ||
        op == MERIDIAN_NATIVE_MONOTONIC_NS_V1)
        assert(!q->a && !q->b && !q->c && !q->d);
    switch(op) {
    case MERIDIAN_NATIVE_INFO_V1:
        return f.info_queries++ ? f.info : (Reply){0,AVAILABLE};
    case MERIDIAN_NATIVE_PID_V1: return (Reply){0,37};
    case MERIDIAN_NATIVE_MONOTONIC_NS_V1:
        ++f.time_queries;
        ++samples;
        if (f.clock_source) { ++real_checks; return sample_now(); }
        return f.sample;
    case MERIDIAN_NATIVE_HOSTNAME_V1:
        assert(!q->b && !q->c && !q->d && q->a == f.labels++ && q->a < 8);
        return (Reply){0,q->a ? 0 : 0x74736f68};
    case MERIDIAN_NATIVE_READ_V1:
        assert(q->a == INPUT && p && q->c == 1 && q->d == UINT64_MAX);
        if (!*f.input) return (Reply){0,0};
        *(uint8_t *)(uintptr_t)q->b = (uint8_t)*f.input++;
        return (Reply){0,1};
    case MERIDIAN_NATIVE_WRITE_V1: {
        size_t n=q->c;
        assert(p && n && n<=256);
        if (q->a == ERROR) {
            assert(!q->d);
            if(n>3) n=3;
            append(f.err,sizeof f.err,p,n);
            return (Reply){0,n};
        }
        assert(q->d == UINT64_MAX && (q->a == OUTPUT || q->a == WRITER));
        ++f.writes;
        if (f.write_mode==STOP || (f.write_mode==PARTIAL && f.writes>1)) return (Reply){MERIDIAN_NATIVE_IO_V1,0};
        if (f.write_mode==ZERO) return (Reply){0,0};
        if (f.write_mode==EXCESS) return (Reply){0,n+1};
        if (n>f.short_limit) n=f.short_limit;
        if (q->a==OUTPUT) append(f.out,sizeof f.out,p,n);
        else { assert(f.stage && !f.finish); append(f.file,sizeof f.file,p,n); }
        return (Reply){0,n};
    }
    case MERIDIAN_NATIVE_SEND_V1: {
        uint64_t writer, seq;
        assert(f.pair && !f.pending && q->a==CONTROL && q->c==56 && q->d==UINT64_MAX);
        assert(!memcmp(p,"MHO1",4) && !p[6] && !p[7]);
        memcpy(&writer,p+8,8); memcpy(&seq,p+16,8);
        assert(seq == ++f.seq);
        f.pending=p[4];
        if (!f.stage) {
            assert(!writer && p[5]==5 && !memcmp(p+24,"t.txt",5));
            assert(f.pending==1 || f.pending==2);
            f.stage=f.pending;
            ++transactions;
        } else {
            assert(!f.finish && writer==WRITER && !p[5] && (f.pending==3 || f.pending==4));
            f.finish=f.pending;
        }
        return (Reply){0,56};
    }
    case MERIDIAN_NATIVE_RECV_V1: {
        assert(f.pair && f.pending && q->a==RECEIPT && q->c==64 && q->d==0);
        uint64_t reply[3]={0x314f484d,0,f.seq};
        if (f.broker_failure==f.pending) reply[0]|=(uint64_t)MERIDIAN_NATIVE_DENIED_V1<<32;
        else if (f.pending<=2) reply[1]=WRITER;
        memcpy((void *)(uintptr_t)q->b,reply,24);
        f.pending=0;
        return (Reply){0,24};
    }
    default: assert(!"unexpected operation");
    }
    return (Reply){MERIDIAN_NATIVE_UNKNOWN_V1,0};
}

static void fresh(void) {
    memset(&f,0,sizeof f);
    f.info=(Reply){0,AVAILABLE};
    f.short_limit=256;
}
static void check(const char *s, bool interactive, uint32_t status, const char *out, const char *err,
                  unsigned info, unsigned clock) {
    _Alignas(16) struct { Entry h; uint8_t payload[256]; } block={0};
    Field args[]={{(const uint8_t *)"/bin/mrdsh",10},{(const uint8_t *)"-i",2}};
    struct meridian_start_pack_result_v1 built =
        meridian_start_pack_v1(block.payload,sizeof block.payload,args,interactive?2:1,NULL,0);
    assert(!built.status);
    block.h = (Entry){MERIDIAN_NATIVE_TAG_V1,64+built.size,17,37,
                      {INPUT,OUTPUT,ERROR,f.pair ? CONTROL : 0,f.pair ? RECEIPT : 0}};
    f.input=s;
    uint32_t actual=mrdsh_entry_v1(&block.h,block.h.bytes);
    if (actual!=status || strcmp(f.out,out) || strcmp(f.err,err) ||
        f.info_queries!=info || f.time_queries!=clock || f.pending) {
        fprintf(stderr,"check %u: status=%u input=%s out=[%s] err=[%s] info=%u clock=%u\n",
                checks+1,actual,s,f.out,f.err,f.info_queries,f.time_queries);
        assert(!"mismatch");
    }
    ++checks;
}

#ifdef MRD_INSTALLED_MONOTONIC
static const char unavailable[]="mrdsh: uptime unavailable\n";
static const char invalid[]="mrdsh: invalid operation result\n";
static void display(uint64_t ns, bool real) {
    uint64_t total=ns/NS;
    char expected[64];
    snprintf(expected,sizeof expected,"%"PRIu64":%02"PRIu64":%02"PRIu64"\n",total/3600,total/60%60,total%60);
    fresh();
    f.clock_source=real;
    f.sample=(Reply){0,ns};
    f.short_limit=checks%15+1;
    check(checks%3==0?"  uptime \t\r\n":(checks%3==1?"uptime\n":"uptime"),false,0,expected,"",2,1);
    assert(f.writes==(strlen(expected)+f.short_limit-1)/f.short_limit);
}
static void times(void) {
    const uint64_t edge[]={0,1,9,10,59,60,61,3599,3600,3601,35999,36000,86399,86400,90123,
                           360000,3600000,36000000,360000000,3600000000,UINT32_MAX,1ULL<<32,18446744073ULL};
    for (size_t i=0;i<sizeof edge/sizeof edge[0];++i) {
        uint64_t at=edge[i]*NS;
        if(at) display(at-1,false);
        display(at,false);
        display(at+1,false);
    }
    display(UINT64_MAX-1,false);
    uint64_t seq=17;
    for(unsigned i=0;i<512;++i) {
        seq=seq*6364136223846793005ULL+1;
        display(seq,false);
    }
    fresh(); f.clock_source=true;
    check("uptime\n",false,1,"",unavailable,2,1);
    assert(os_clock_start_v1(1193182,11932));
    const uint64_t counts[]={0,1,99,100,101,5999,6000,359994,359995,360000,
                             8640000,1ULL<<32,1ULL<<40,UINT64_MAX};
    for(size_t i=0;i<sizeof counts/sizeof counts[0];++i) {
        ticks=counts[i];
        __uint128_t ns=(__uint128_t)ticks*11932*NS/1193182;
        display(ns>=UINT64_MAX?UINT64_MAX-1:(uint64_t)ns,true);
    }
}
static void replies(void) {
    fresh(); f.info.value &= ~BIT(MONOTONIC_NS);
    check("uptime\n",false,1,"",unavailable,2,0);
    fresh(); f.info.value = BIT(MONOTONIC_NS);
    check("uptime\n",false,125,"",invalid,2,0);
    fresh(); f.info.value &= ~BIT(WAIT);
    check("uptime\n",false,125,"",invalid,2,0);
    fresh(); f.sample.value=UINT64_MAX;
    check("uptime\n",false,125,"",invalid,2,1);
    for(unsigned err=1;err<=MERIDIAN_NATIVE_RETRY_V1+1;++err) {
        for(unsigned val=0;val<=1;++val) {
            bool bad=val || err>MERIDIAN_NATIVE_RETRY_V1;
            fresh(); f.info=(Reply){err,val};
            check("uptime\n",false,bad?125:1,"",bad?invalid:unavailable,2,0);
            fresh(); f.sample=(Reply){err,val};
            check("uptime\n",false,bad?125:1,"",bad?invalid:unavailable,2,1);
        }
    }
    fresh(); f.sample.status=MERIDIAN_NATIVE_UNAVAILABLE_V1;
    check("LANG=zh-CN\nuptime\n",false,1,"","mrdsh: 运行时间不可用\n",2,1);
    fresh(); f.info.value=0;
    check("LANG=zh-TW\nuptime\n",false,1,"","mrdsh: 運行時間無法使用\n",2,0);
    fresh(); f.info.value=0;
    check("uptime\necho ok\n",false,0,"ok\n",unavailable,2,0);
}
static void syntax(void) {
    const char *bad[]={"uptime now","uptime --","uptime ''","'uptime'","\"uptime\"","up\\time",
        "T=uptime\n$T","T=time\nup$T","uptime >","uptime >> ../abc","uptime > $T"};
    for(size_t i=0;i<sizeof bad/sizeof bad[0];++i) {
        fresh(); check(bad[i],false,2,"","mrdsh: syntax error\n",1,0);
    }
    fresh(); check("uptime\nuptime\n",false,0,"0:00:00\n0:00:00\n","",3,2);
    fresh(); check("A=one\necho $A\nuptime\nhistory\nexit\n",true,0,"one\n0:00:00\n1  echo $A\n",
                   "mrdsh> mrdsh> mrdsh> mrdsh> mrdsh> ",2,1);
    fresh(); check("uptime > t.txt\n",false,1,"","mrdsh: file service unavailable\n",2,1);
    fresh(); check("uptime >> t.txt\n",false,1,"","mrdsh: file service unavailable\n",2,1);
    for(unsigned mode=STOP;mode<=PARTIAL;++mode) {
        fresh(); f.write_mode=mode; f.short_limit=2;
        check("uptime\n",false,1,mode==PARTIAL?"0:":"",
              (mode==STOP || mode==PARTIAL)?"mrdsh: output failed\n":invalid,2,1);
    }
#ifdef MRD_INSTALLED_OUTPUT
    for(unsigned op=1;op<=2;++op) {
        const char *s=op==1 ? "uptime > t.txt\n" : "uptime >> t.txt\n";
        fresh(); f.pair=true; f.short_limit=1; f.sample.value=90123*NS;
        check(s,false,0,"","",2,1);
        assert(f.stage==op && f.finish==4 && !strcmp(f.file,"25:02:03\n") && f.writes==9);
        fresh(); f.pair=true; f.write_mode=PARTIAL; f.short_limit=2;
        check(s,false,1,"","mrdsh: output failed\n",2,1);
        assert(f.stage==op && f.finish==3 && !strcmp(f.file,"0:"));
        fresh(); f.pair=true; f.broker_failure=op;
        check(s,false,1,"","mrdsh: file service unavailable\n",2,1);
        assert(f.stage==op && !f.finish && !f.writes);
        fresh(); f.pair=true; f.broker_failure=4;
        check(s,false,1,"","mrdsh: output failed\n",2,1);
        assert(f.stage==op && f.finish==4);
        fresh(); f.pair=true; f.sample.status=MERIDIAN_NATIVE_UNAVAILABLE_V1;
        check(s,false,1,"",unavailable,2,1);
        assert(!f.stage && !f.finish && !f.writes);
        fresh(); f.pair=true; f.sample.value=UINT64_MAX;
        check(s,false,125,"",invalid,2,1);
        assert(!f.stage && !f.finish && !f.writes);
    }
#endif
}
#endif
int main(void) {
    fresh(); check("A=one\necho $A\necho -- off\necho 'on'\nhistory\nexit\n",true,0,
                   "one\noff\non\n1  echo $A\n2  echo -- off\n3  echo 'on'\n",
                   "mrdsh> mrdsh> mrdsh> mrdsh> mrdsh> mrdsh> ",1,0);
    fresh(); check("echo off\n",false,1,"","mrdsh: terminal echo control unavailable\n",1,0);
    fresh(); check("echo x > x.txt\n",false,1,"","mrdsh: file service unavailable\n",1,0);
#ifdef MRD_INSTALLED_HOSTNAME
    fresh(); check("hostname\n",false,0,"host\n","",2,0); assert(f.labels==8);
    fresh(); check("hostname > t.txt\n",false,2,"","mrdsh: syntax error\n",1,0);
#else
    fresh(); check("hostname\n",false,127,"","mrdsh: no program grant\n",1,0);
#endif
#ifdef MRD_INSTALLED_MONOTONIC
    times(); replies(); syntax();
#else
    fresh(); check("uptime\n",false,127,"","mrdsh: no program grant\n",1,0);
    fresh(); check("uptime > t.txt\n",false,127,"","mrdsh: no program grant\n",1,0);
#endif
    printf("checks=%u samples=%u clock_leaf=%u staged=%u OK\n",checks,samples,real_checks,transactions);
    return 0;
}
