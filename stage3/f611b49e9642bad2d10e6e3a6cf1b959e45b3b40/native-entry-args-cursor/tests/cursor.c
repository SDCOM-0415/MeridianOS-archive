#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <os/native_abi.h>
#include <meridian/native_args.h>

typedef struct meridian_native_entry_v1 Entry;
typedef struct meridian_start_field_v1 Field;
typedef struct meridian_native_args_v1 Cursor;
typedef struct os_native_binding_v1 Binding;
typedef struct { Entry entry; uint8_t data[4096+16]; } Record;
typedef struct {
    Field value;
    uint64_t pid,output;
    uint32_t hz,status;
    uint16_t argc,envc;
} Meta;
#ifdef __cplusplus
extern "C"
#endif
int inspect(const uint8_t *,size_t,Field *,Meta *);

#ifdef __cplusplus
#define ALIGN alignas(16)
#else
#define ALIGN _Alignas(16)
#endif

ALIGN static Record rec;
static const Binding binding={UINT64_C(0x8000000000012345),100,0,{0,12,0,0,0}};
static uint8_t raw[4096], values[4096], names[64][72];
static Field argvv[64], envv[64];
static unsigned accepted,rejected,steps,empty,malformed;

static Field field(const void *p,size_t n)
{
    const Field f={(const uint8_t *)p,n};
    return f;
}

static void bad(const void *record,size_t n)
{
    /* Use exactly sized heap objects for truncated, aligned inputs so
     * AddressSanitizer can check both the prefix and the final item. */
    uint8_t *copy=NULL;
    if(n && ((uintptr_t)record&15u)==0) {
        copy=(uint8_t *)malloc(n);
        assert(copy && ((uintptr_t)copy&15u)==0);
        memcpy(copy,record,n);
        record=copy;
    }
    Cursor c={values,sizeof values,103,17,2,1};
    uint8_t old[sizeof c];
    memcpy(old,&c,sizeof c);
    assert(!meridian_native_args_open_v1(record,n,&c));
    assert(!memcmp(old,&c,sizeof c));
    Field out[64];
    Meta m;
    uint8_t a[sizeof out],b[sizeof m];
    memset(out,0,sizeof out);
    memset(&m,0,sizeof m);
    m.hz=19;
    out[0].length=277;
    memcpy(a,out,sizeof out);
    memcpy(b,&m,sizeof m);
    assert(inspect((const uint8_t *)record,n,out,&m)==0);
    assert(!memcmp(a,out,sizeof out) && !memcmp(b,&m,sizeof m));
    free(copy);
    ++rejected;
}

static void put16(uint8_t *p,size_t n)
{
    p[0]=(uint8_t)n; p[1]=(uint8_t)(n>>8);
}

static void bad_block(const uint8_t *src,size_t len)
{
    /* Independent kernel codec must reject the same malformed block
     * without changing its destination. SDK sees a well-formed header. */
    assert(len<=4096);
    uint8_t dst[4160],old[4160];
    memset(dst,0x5a,sizeof dst);
    memcpy(old,dst,sizeof dst);
    struct os_native_prepared_v1 p=os_native_prepare_v1(binding,src,(uint32_t)len,dst,sizeof dst);
    assert(p.status && !p.bytes && !p.argc && !p.envc && !memcmp(dst,old,sizeof dst));
    rec.entry.bytes=(uint32_t)(64+len);
    memcpy(rec.data,src,len);
    bad(&rec,64+len);
    ++malformed;
}

static void valid(size_t na,size_t ne)
{
    struct meridian_start_pack_result_v1 pack=meridian_start_pack_v1(raw,sizeof raw,argvv,na,envv,ne);
    assert(pack.status==0);
    struct os_native_prepared_v1 prep=os_native_prepare_v1(binding,raw,pack.size,
        (uint8_t *)&rec,sizeof rec);
    assert(!prep.status && prep.bytes==64+pack.size && prep.argc==na && prep.envc==ne);
    size_t n=prep.bytes;
    uint8_t copy[sizeof rec];
    memcpy(copy,&rec,n);

    Cursor c;
    assert(!meridian_native_args_open_v1(&rec,n,NULL));
    assert(meridian_native_args_open_v1(&rec,n,&c));
    assert(c.argc==na && c.envc==ne && !c.index && c.offset==8 &&
           c.data==rec.data && c.size==pack.size);
    Field out[64];
    Meta m;
    assert(inspect((const uint8_t *)&rec,n,out,&m)==1);
    assert(m.pid==binding.pid && m.output==binding.handles.output && m.hz==binding.tick_hz &&
           m.argc==na && m.envc==ne);
    const uint8_t key[]={'A'};
    struct meridian_start_result_v1 value=meridian_start_env_v1(c.data,c.size,key,1);
    assert(m.status==value.status);
    if (ne) {
        assert(!m.status && value.length==envv[0].length-2 &&
            m.value.data==c.data+value.offset && m.value.length==value.length);
        assert(!value.length || !memcmp(m.value.data,envv[0].data+2,value.length));
    } else {
        assert(m.status==MERIDIAN_START_MISSING_V1 && !m.value.data && !m.value.length);
    }

    size_t offset=8;
    for(size_t i=0;i<na;++i) {
        Field f=field(values,1);
        uint8_t old[sizeof c];
        memcpy(old,&c,sizeof c);
        assert(!meridian_native_args_next_v1(&c,NULL) && !memcmp(old,&c,sizeof c));
        assert(meridian_native_args_next_v1(&c,&f));
        offset+=2;
        assert(f.data==rec.data+offset && f.length==argvv[i].length);
        assert(f.data==out[i].data && f.length==out[i].length);
        if (f.length) assert(!memcmp(f.data,argvv[i].data,f.length));
        else ++empty;
        offset+=f.length;
        assert(offset<=pack.size && c.offset==offset && c.index==i+1);
        ++steps;
    }
    assert(c.index==na);
    if (ne) assert(offset<c.size);
    else assert(offset==c.size);
    uint8_t old[sizeof c];
    memcpy(old,&c,sizeof c);
    Field sentinel=field(values,93);
    for(int i=0;i<2;++i) {
        assert(!meridian_native_args_next_v1(&c,&sentinel));
        assert(sentinel.data==values && sentinel.length==93 && !memcmp(old,&c,sizeof c));
    }
    assert(!meridian_native_args_next_v1(NULL,&sentinel));
    assert(sentinel.data==values && sentinel.length==93);
    assert(!memcmp(copy,&rec,n));
    ++accepted;
}

int main(void)
{
    assert(sizeof(Entry)==64 && offsetof(Record,data)==64 && sizeof(Record)>=4176);
    for(size_t i=0;i<sizeof values;++i) values[i]=(uint8_t)(1+i%255);
    /* All 4,086 native start block sizes, including the maximum field. */
    for(size_t n=11;n<=4096;++n) {
        argvv[0]=field(values,n-10);
        valid(1,0);
        assert(rec.entry.bytes==64+n);
    }
    ALIGN Record whole=rec;
    ALIGN uint8_t shifted[sizeof rec+16];
    for(size_t k=1;k<16;++k) {
        memcpy(shifted+k,&whole,4160);
        bad(shifted+k,4160);
    }
    Cursor sentinel={values,1,9,2,0,1};
    assert(!meridian_native_args_open_v1(NULL,75,&sentinel) && sentinel.data==values &&
           sentinel.offset==9 && sentinel.index==1);
    for(size_t n=0;n<4160;++n) bad(&whole,n);
    bad(&whole,4161);
    bad(&whole,sizeof whole);
    /* Also update both length words while trimming into the final field. */
    for(size_t n=8;n<4096;++n) {
        put16(raw+2,n);
        bad_block(raw,n);
    }
    rec=whole; rec.entry.tag+=1; bad(&rec,4160);
    rec=whole; rec.entry.tick_hz=0; bad(&rec,4160);
    rec=whole; rec.entry.pid=0; bad(&rec,4160);
    rec=whole; rec.entry.bytes=75; bad(&rec,4160);
    rec=whole; rec.entry.bytes=4161; bad(&rec,4161);
    rec=whole; rec.entry.handles.output=0;
    Cursor missing;
    assert(meridian_native_args_open_v1(&rec,4160,&missing)); /* no rights assumed */
    Field no_rights[64]; Meta m;
    assert(inspect((const uint8_t *)&rec,4160,no_rights,&m)==1 && !m.output);

    /* All argc/envc pairs. Empty, high-bit, non-UTF-8 and embedded '='. */
    for(unsigned i=0;i<64;++i) {
        argvv[i]=field(values+200+i,(i%7==0 && i)?0:(i*11%19+1));
        int n=snprintf((char *)names[i],sizeof names[i],"F%02u=v=%u",i,i);
        assert(n>0 && n<72);
        envv[i]=field(names[i],(size_t)n);
    }
    const uint8_t a_hi[]={'A','=',0xf8,'=',0x80};
    envv[0]=field(a_hi,sizeof a_hi);
    envv[1]=field("AA=",3);
    memset(names[63],'Z',64);
    names[63][64]='=';
    envv[63]=field(names[63],65);
    for(size_t na=1;na<=64;++na)
        for(size_t ne=0;ne<=64;++ne) valid(na,ne);
    assert(!argvv[63].length && rec.entry.bytes<4160);
    argvv[63]=field(values,4160-rec.entry.bytes);
    valid(64,64); assert(rec.entry.bytes==4160);
    envv[0]=field("A=",2);
    argvv[0]=field("p",1);
    argvv[1]=field(NULL,0);
    valid(2,1); valid(2,0); /* empty last value / last argument, exactly at end */
    argvv[1]=field(values,4083);
    valid(2,0); assert(rec.entry.bytes==4160);
    argvv[1]=field(values,1);
    valid(1,64);
    size_t n=rec.entry.bytes-64;
    assert(raw[n-1]=='=');
    raw[n-1]='x'; bad_block(raw,n); /* no separator in last name */
    raw[n-1]='='; raw[n-2]=0; bad_block(raw,n);
    raw[n-2]='Z'; raw[n-65]='1'; bad_block(raw,n);
    raw[n-65]='Z'; raw[n-1]='Z'; raw[n]='=';
    put16(raw+n-67,66); put16(raw+2,n+1); bad_block(raw,n+1); /* name exceeds 64 */
    valid(1,2);
    n=rec.entry.bytes-64;
    assert(n==20);
    raw[n-2]='='; bad_block(raw,n); /* second item is A==: duplicate key A */
    raw[n-2]='A'; raw[13]='Z'; bad_block(raw,n); /* out of order */
    raw[13]='A'; raw[0]=2; bad_block(raw,n);
    raw[0]=1; raw[2]++; bad_block(raw,n);
    raw[2]--; raw[4]=65; bad_block(raw,n);
    raw[4]=1; raw[6]=65; bad_block(raw,n);
    raw[6]=2; raw[10]=0; bad_block(raw,n);
    raw[10]='p'; put16(raw+2,n+1); raw[n]=1; bad_block(raw,n+1);
    /* Byte library permits zero arguments and empty argv[0]; D-028 does not. */
    struct meridian_start_pack_result_v1 p=meridian_start_pack_v1(raw,sizeof raw,NULL,0,envv,1);
    assert(!p.status && meridian_start_arg_v1(raw,p.size,0).status==MERIDIAN_START_MISSING_V1);
    bad_block(raw,p.size);
    argvv[0]=field(NULL,0);
    p=meridian_start_pack_v1(raw,sizeof raw,argvv,2,envv,1);
    struct meridian_start_result_v1 item=meridian_start_arg_v1(raw,p.size,0);
    assert(!p.status && !item.status && !item.length);
    bad_block(raw,p.size);
    printf("PASS records=%u steps=%u empty=%u rejected=%u dual_reject=%u\n",
        accepted,steps,empty,rejected,malformed);
    return 0;
}
