/* Host-only: same built x86_64-unknown-none native.o, logind, account and SDK objects.
 * Replace the SysV call adapter, never the entry or service. No boot or credentials. */
#include <meridian/native.h>
#include <assert.h>
#include <stdio.h>
#include <string.h>
typedef struct meridian_native_entry_v1 Entry;
typedef struct meridian_native_reply_v1 Reply;
typedef struct meridian_native_call_v1 Call;
extern uint32_t mrd_logind_v1(const Entry *, uint32_t, uintptr_t);
enum { ORDINARY, READ_OFFER, STOP, CLOSED, WRONG_PID, SPURIOUS, OVERFLOW, DUPLICATE,
       ERROR_FAIL, TRUNCATED, WRONG_ARG, RESERVED, ZERO_RATE, BAD_INFO, BAD_CLOCK, NMODES };
static unsigned mode, writes, ticks, calls, recv_count;
static uint64_t mask;
static const char reason[] = "logind: trusted installed login, secure terminal, credential store or session broker unavailable\n";
static Reply ok(uint64_t value) {return (Reply){0,value};}
static Reply err(uint64_t status) {return (Reply){status,0};}
Reply mrd_logind_call_v1(const Call *r) {
    unsigned op = (unsigned)r->selector;
    assert(r->selector == (MERIDIAN_NATIVE_TAG_V1 | op) && ++calls < 12);
    switch (op) {
    case MERIDIAN_NATIVE_INFO_V1:
        assert(calls==1 && !(r->a|r->b|r->c|r->d));
        return ok(mask);
    case MERIDIAN_NATIVE_PID_V1:
        assert(calls==2 && !(r->a|r->b|r->c|r->d));
        return ok(mode==WRONG_PID ? 92:91);
    case MERIDIAN_NATIVE_RECV_V1:
        assert(r->a==45 && r->b && r->c==64 && !r->d && ++recv_count==1);
        if (mode==STOP || mode==SPURIOUS) {
            memcpy((void *)(uintptr_t)r->b, mode==STOP?"stop-v1":"bad-end", 7);
            return ok(7);
        }
        if (mode==CLOSED) return err(MERIDIAN_NATIVE_CLOSED_V1);
        return err(MERIDIAN_NATIVE_AGAIN_V1);
    case MERIDIAN_NATIVE_TICKS_V1:
        assert(!(r->a|r->b|r->c|r->d) && ++ticks==1);
        if(mode==BAD_CLOCK) return err(MERIDIAN_NATIVE_IO_V1);
        return ok(mode==OVERFLOW?UINT64_MAX-3000:77);
    case MERIDIAN_NATIVE_WRITE_V1:
        assert(r->a==43 && r->b && r->c && r->c<=256 && !r->d && ++writes==1);
        if(mode==ORDINARY || mode==READ_OFFER || mode==ERROR_FAIL) {
            assert(r->c==sizeof reason-1 && !memcmp((const void *)(uintptr_t)r->b,reason,sizeof reason-1));
        }
        if(mode==ERROR_FAIL) return err(MERIDIAN_NATIVE_DENIED_V1);
        return ok(r->c);
    default:
        /* In particular reject any accidental READ, READY SEND, SPAWN or user work. */
        assert(0);
    }
}
int main(void) {
    static const unsigned expected[] = {5,5,10,9,3,9,6,4,5,1,1,1,1,2,6};
    _Static_assert(sizeof expected / sizeof *expected == NMODES,"test length");
    for (mode=0; mode<NMODES; ++mode) {
        _Alignas(16) struct { Entry e; uint16_t h[5]; uint8_t name[12]; } in = {
            {MERIDIAN_NATIVE_TAG_V1,86,100,91,{41,42,43,44,45}},
            {1,22,1,0,12},"/sbin/logind"
        };
        calls=writes=ticks=recv_count=0;
        mask=15 | (1u<<8) | (1u<<9) | (1u<<10);
        if(mode!=ORDINARY) mask|=1u<<7;
        if(mode==BAD_INFO) mask ^= 1u<<10;
        if(mode==WRONG_ARG) in.name[11]='x';
        if(mode==ZERO_RATE) in.e.tick_hz=0;
        if(mode==DUPLICATE) in.e.handles.output=in.e.handles.input;
        uint32_t result=mrd_logind_v1(&in.e,mode==TRUNCATED?85:86,mode==RESERVED);
        assert(result==expected[mode]);
        if(result==1) assert(!calls);
        if(result==5) assert(calls==5 && ticks==1 && writes==1 && recv_count==1);
        printf("case=%u result=%u calls=%u stderr=%u ticks=%u recv=%u read=0 send=0\n",
               mode,result,calls,writes,ticks,recv_count);
    }
    printf("PASS: %u fixed-program denial cases, including READ offered vs absent and STOP.\n",NMODES);
}
