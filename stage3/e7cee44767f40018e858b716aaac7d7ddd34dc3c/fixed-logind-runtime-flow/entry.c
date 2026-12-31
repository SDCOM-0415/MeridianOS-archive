/* Host-only SysV boundary for the exact bare native.o, SDK and libraries.
 * Synthetic replies only. Never link the ET_EXEC entry or run the ELF here. */
#include <meridian/native.h>
#include <assert.h>
#include <stdio.h>
#include <string.h>
typedef struct meridian_native_entry_v1 Entry;
typedef struct meridian_native_reply_v1 Reply;
typedef struct meridian_native_call_v1 Call;
extern uint32_t mrd_logind_v1(const Entry *, uint32_t, uintptr_t);
enum {
    NO_READ, VALID, STOP, CLOSED, WRONG_PID, SPURIOUS, OVERFLOW, DUPLICATE,
    ERROR_FAIL, TRUNCATED, WRONG_ARG, RESERVED, ZERO_RATE, BAD_INFO, BAD_CLOCK,
    PARTIAL, EOF_READ, LONG_READ, DENIED, LATE, REVOKED, EMPTY_AGAIN, RETRY,
    TWICE, PARK_STOP, PARK_CLOSED, PARK_STALE, PARK_CANCEL, PARK_AGAIN, PARK_BAD,
    EARLY_CLOCK, AFTER_STOP, AFTER_CLOSE, AFTER_CANCEL, AFTER_LATE, AFTER_BACK,
    AFTER_SPURIOUS, UNKNOWN_BIT, PTY, WAIT, FAMILY, SHARED, FULL_ERROR, EXPIRE,
    LIMIT_RETRY, MANY, NO_PROGRESS, LOST, UNKNOWN_STATUS, MALFORMED, NMODES
};
static unsigned mode, opens, writes, ticks, calls, receives, reads, parks, layout, flip;
static uint64_t mask, now;
static const char unavailable[] = "logind: trusted installed login, secure terminal, credential store or session broker unavailable\n";
static const char malformed[] = "logind: service failure\n";
static Reply ok(uint64_t v) {return (Reply){0,v};}
static Reply err(uint64_t s) {return (Reply){s,0};}
static void encode(unsigned char *p) {
    assert(layout==1 || layout==2);
    const uint64_t words[7]={1u | (184ull<<16) | (5ull<<32) | ((uint64_t)layout<<48),
                             100,65,59,11,23,layout==1 ? 0 : 37};
    memset(p,0,184); memcpy(p,words,56);
    for (unsigned i=0;i< (layout==1?32:64);++i) p[56+i]=p[120+i]=(unsigned char)(1+i/16);
    if(mode==MALFORMED) p[flip]^=1;
}
Reply mrd_logind_call_v1(const Call *r) {
    unsigned op=(unsigned)r->selector;
    assert(r->selector==(MERIDIAN_NATIVE_TAG_V1|op) && ++calls<3000);
    switch (op) {
    case MERIDIAN_NATIVE_INFO_V1:
        assert(!(r->a|r->b|r->c|r->d));
        if(calls==1) return ok(mask);
        assert(WORKER && opens==1); return ok(mask & ~(1u<<7));
    case MERIDIAN_NATIVE_PID_V1:
        assert(calls==2 && !(r->a|r->b|r->c|r->d)); return ok(mode==WRONG_PID ? 92:91);
    case MERIDIAN_NATIVE_RECV_V1:
        assert(r->a==45 && r->b && r->c==64);
        ++receives;
        if (r->d) {
            ++parks;
            assert(reads==parks && r->d==now+1 && r->d<=577);
            if(mode==PARK_CLOSED) return err(MERIDIAN_NATIVE_CLOSED_V1);
            if(mode==PARK_CANCEL) return err(MERIDIAN_NATIVE_CANCELLED_V1);
            if(mode==PARK_AGAIN) return err(MERIDIAN_NATIVE_AGAIN_V1);
            if(mode==PARK_BAD) return (Reply){MERIDIAN_NATIVE_TIMEOUT_V1,1};
            if(mode==PARK_STOP) {memcpy((void*)(uintptr_t)r->b,"stop-v1",7);return ok(7);}
            if(mode!=PARK_STALE && mode!=NO_PROGRESS) now=r->d;
            if(mode==LIMIT_RETRY) now=577;
            return err(MERIDIAN_NATIVE_TIMEOUT_V1);
        }
        if(receives==1) {
            if(mode==STOP || mode==SPURIOUS) {
                memcpy((void*)(uintptr_t)r->b,mode==STOP?"stop-v1":"bad-end",7);
                return ok(7);
            }
            if(mode==CLOSED) return err(MERIDIAN_NATIVE_CLOSED_V1);
        } else {
            assert(reads && receives==parks+2);
            if(mode==AFTER_STOP || mode==AFTER_SPURIOUS) {
                memcpy((void*)(uintptr_t)r->b,mode==AFTER_STOP?"stop-v1":"bad-end",7);
                return ok(7);
            }
            if(mode==AFTER_CLOSE) return err(MERIDIAN_NATIVE_CLOSED_V1);
            if(mode==AFTER_CANCEL) return err(MERIDIAN_NATIVE_CANCELLED_V1);
            if(mode==AFTER_LATE) now=577;
            if(mode==AFTER_BACK) now=76;
        }
        return err(MERIDIAN_NATIVE_AGAIN_V1);
    case MERIDIAN_NATIVE_TICKS_V1:
        assert(!(r->a|r->b|r->c|r->d)); ++ticks;
        if(mode==BAD_CLOCK) return err(MERIDIAN_NATIVE_IO_V1);
        if(mode==OVERFLOW) return ok(UINT64_MAX-3000);
        return ok(now);
    case MERIDIAN_NATIVE_READ_V1:{
        assert(ticks && r->a==41 && r->b && r->c==184 && r->d==577 && now<r->d);
        ++reads; assert(reads==parks+1);
        unsigned char *p=(void*)(uintptr_t)r->b;
        for (unsigned i=0;i<184;++i)assert(!p[i]); // fresh even after a dirty AGAIN
        encode(p);
        if(mode==PARTIAL)return ok(183);
        if(mode==LONG_READ)return ok(185);
        if(mode==EOF_READ)return ok(0);
        if(mode==DENIED)return err(MERIDIAN_NATIVE_DENIED_V1);
        if(mode==LATE)return err(MERIDIAN_NATIVE_TIMEOUT_V1);
        if(mode==REVOKED)return err(MERIDIAN_NATIVE_CANCELLED_V1);
        if(mode==EMPTY_AGAIN)return (Reply){MERIDIAN_NATIVE_AGAIN_V1,1};
        if(mode==FULL_ERROR)return (Reply){MERIDIAN_NATIVE_IO_V1,184};
        if(mode==UNKNOWN_STATUS)return err(17);
        if(mode==LOST)return err(MERIDIAN_NATIVE_IO_V1);
        if(mode==EARLY_CLOCK)now=76;
        if(mode==EXPIRE)now=577;
        if((mode>=RETRY && mode<=EARLY_CLOCK && reads<=(mode==TWICE?2u:1u)) ||
              (mode>=EXPIRE && mode<=NO_PROGRESS)) {
            memset(p,0x89,184);return err(MERIDIAN_NATIVE_AGAIN_V1);
        }
        return ok(184);
    }
    case MERIDIAN_NATIVE_WRITE_V1:{
        if(WORKER && r->a==42){
            assert(++opens<=2 && !writes && r->b && r->c==8 && r->d==577);
            assert(!memcmp((const void*)(uintptr_t)r->b,opens==1?"auth-v1":"drop-v1",8));
            return ok(8);
        }
        assert(r->a==43 && r->b && r->c && r->c<=256 && !r->d && ++writes==1);
        const void *data=(const void*)(uintptr_t)r->b;
        if(mode==NO_READ || mode==VALID || mode==ERROR_FAIL || mode==RETRY || mode==TWICE ||
             mode==UNKNOWN_BIT || mode==LOST)assert(r->c==sizeof unavailable-1 && !memcmp(data,unavailable,sizeof unavailable-1));
        if(mode==MALFORMED)assert(r->c==sizeof malformed-1 && !memcmp(data,malformed,sizeof malformed-1));
        if(mode==ERROR_FAIL)return err(MERIDIAN_NATIVE_DENIED_V1);
        return ok(r->c);
    }
    default: assert(0); // no READY, SPAWN, ordinary task, secret or session
    }
}
int main(void) {
    static const unsigned expected[] = {
      5,5,10,9,3,9,6,4,5,1,1,1,1,2,6, 8,8,8,5,6,10,8,5,5,
      10,9,6,10,9,9,6, 10,9,10,6,6,9,5,5,5,5,5,8,6,6,6,6,5,8,8
    };
    _Static_assert(sizeof expected/sizeof *expected==NMODES,"test length");
    for(layout=1;layout<=2;++layout) {
        unsigned total=0;
        for(mode=0;mode<NMODES;++mode) {
            // One changed bit in each fixed header field or volume byte.
            for(flip=0;flip<(mode==MALFORMED?184u:1u);++flip) {
                // A single bit of a generation may be independently legitimate.
                if(mode==MALFORMED && flip>=16 && flip<56)continue;
                _Alignas(16) struct { Entry e; uint16_t h[5]; uint8_t name[12]; } in = {
                    {MERIDIAN_NATIVE_TAG_V1,86,100,91,{41,42,43,44,45}},
                    {1,22,1,0,12},"/sbin/logind"
                };
                opens=calls=writes=ticks=receives=reads=parks=0;now=77;
                mask=15 | (1u<<8) | (1u<<9) | (1u<<10);
                if(mode!=NO_READ)mask|=1u<<7;
                if(mode==UNKNOWN_BIT)mask|=1ull<<61;
                if(mode==PTY)mask|=1u<<6;
                if(mode==WAIT || mode==FAMILY)mask|=1u<<5;
                if(mode==FAMILY)mask|=1u<<4;
                if(mode==BAD_INFO)mask^=1u<<10;
                if(mode==WRONG_ARG)in.name[11]='x';
                if(mode==ZERO_RATE)in.e.tick_hz=0;
                if(mode==DUPLICATE)in.e.handles.output=in.e.handles.input;
                if(mode==SHARED)in.e.handles.output=in.e.handles.error;
                uint32_t result=mrd_logind_v1(&in.e,mode==TRUNCATED?85:86,mode==RESERVED);
                if(result!=expected[mode])fprintf(stderr,"FAIL layout=%u mode=%u flip=%u result=%u expected=%u\n",layout,mode,flip,result,expected[mode]);
                assert(result==expected[mode]);
                assert(opens==2u*(unsigned)(WORKER && (mode==VALID || mode==ERROR_FAIL || mode==RETRY || mode==TWICE || mode==UNKNOWN_BIT)));
                if(result==1)assert(!calls);
                if(mode==RETRY || mode==TWICE)assert(reads==(mode==TWICE?3u:2u) && receives==parks+2);
                else if(mode==MANY)assert(reads==500 && parks==500);
                else if(mode==NO_READ || mode==PTY || mode==WAIT || mode==FAMILY || mode==SHARED ||
                   (mode>=STOP && mode<=BAD_CLOCK && mode!=ERROR_FAIL))assert(!reads);
                else assert(reads==1);
                if(mode==VALID || mode==UNKNOWN_BIT)assert(receives==2 && ticks==2);
                if(mode==MALFORMED)assert(receives==1 && writes==1);
                ++total;
            }
        }
        printf("layout=%u scenarios=%u including 144 mutations; fixed deadline, STOP and no READY/SEND/SPAWN: PASS\n",layout,total);
    }
}
