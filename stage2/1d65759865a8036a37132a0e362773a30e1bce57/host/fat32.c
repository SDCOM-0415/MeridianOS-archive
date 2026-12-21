/* Host conformance for the bounded FAT32 DATA partition. Build against the
 * same rustc no_std flags used for the guest and run this with assertions on.
 */
#include <os/fat32.h>
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

enum { N = 126976, RESERVED=32, FAT=1024, ROOT=2080 };
static uint8_t image[N][512];
static char capture[4096];
static size_t at;
static unsigned writes, flushes, ops, fail_at;
static bool read_error;

static inline bool device(uint64_t *count) { *count = N; return true; }
static bool read512(uint32_t sector, void *dst) {
    assert(sector < N);
    if (read_error) return false;
    memcpy(dst, image[sector], 512);
    return true;
}
static bool write512(uint32_t sector,const void *src) {
    assert(sector>=RESERVED && sector<N);
    if (++ops == fail_at) return false;
    ++writes;
    memcpy(image[sector],src,512);
    return true;
}
static bool flush(void) { if(++ops==fail_at)return false; ++flushes; return true; }
static struct os_data_io_v1 io={1,sizeof io,device,read512,write512,flush};

static void p16(uint8_t *dst,uint16_t n){dst[0]=n;dst[1]=n>>8;}
static void p32(uint8_t *dst,uint32_t n){p16(dst,n);p16(dst+2,n>>16);}
static uint32_t g32(const uint8_t *b){return b[0]|((uint32_t)b[1]<<8)|((uint32_t)b[2]<<16)|((uint32_t)b[3]<<24);}
static void set_fat(unsigned c,uint32_t n) {
    p32(image[RESERVED+c/128]+4*(c%128),n);
    p32(image[RESERVED+FAT+c/128]+4*(c%128),n);
}
static void format(void) {
    memset(image,0,sizeof image);
    writes=flushes=ops=fail_at=0;
    read_error=false;
    uint8_t *b=image[0];
    b[0]=0xeb;b[1]=0x58;b[2]=0x90;memcpy(b+3,"MERIDIAN",8);
    p16(b+11,512);b[13]=1;p16(b+14,32);b[16]=2;b[21]=0xf8;
    p32(b+32,N);p32(b+36,FAT);p32(b+44,2);p16(b+48,1);p16(b+50,6);
    p16(b+24,63);p16(b+26,255);p32(b+28,133120);b[64]=0x80;b[66]=0x29;
    memcpy(b+67,"MRDD",4);memcpy(b+71,"NO NAME    FAT32   ",19);p16(b+510,0xaa55);
    memcpy(image[6],b,512);
    b=image[1];
    p32(b,0x41615252);p32(b+484,0x61417272);p32(b+488,UINT32_MAX);
    p32(b+492,UINT32_MAX);p32(b+508,0xaa550000);
    memcpy(image[7],b,512);
    set_fat(0,0x0ffffff8);set_fat(1,0x0fffffff);set_fat(2,0x0fffffff);
}

static void collect(void *ctx,const char *buf,size_t len){
    assert(ctx==&at && len && len<sizeof capture-at);
    memcpy(capture+at,buf,len);at+=len;capture[at]=0;
}
static const char *cmd(unsigned tty,const char *line) {
    at=0;capture[0]=0;
    assert(os_fat32_command_v1(tty,line,strlen(line),1,collect,&at));
    return capture;
}
static void expect(unsigned tty,const char *line,const char *s) {
    const char *got=cmd(tty,line);
    if(strcmp(got,s)){
        fprintf(stderr,"%s: wanted [%s], got [%s]\n",line,s,got);
        abort();
    }
}
static void fault_paths(void) {
    uint8_t before[512], snapshot[3][512];
    // write/save in a clean directory: DATA, FAT mirror 1 and 2, flush,
    // directory sector, flush, then FREE FAT mirror 1 and 2, flush.
    for (unsigned fail = 1;fail<=9;++fail) {
        format();
        assert(os_fat32_mount_v1(&io));
        expect(0,"write keep.txt old","");
        memcpy(before,image[ROOT+1],512);
        memcpy(snapshot[0],image[0],512);
        memcpy(snapshot[1],image[1],512);
        memcpy(snapshot[2],image[7],512);
        fail_at=ops+fail;
        expect(0,"write keep.txt new","FAT32 DATA damaged or I/O failed; offline.\n");
        const unsigned at_fault = ops;
        expect(0,"write keep.txt never","FAT32 DATA unavailable.\n");
        assert(at_fault==ops);
        assert(!memcmp(before,image[ROOT+1],512));
        assert(!memcmp(snapshot[0],image[0],512));
        assert(!memcmp(snapshot[1],image[1],512));
        assert(!memcmp(snapshot[2],image[7],512));
        if (fail!=3 && fail!=8) {
            assert(os_fat32_mount_v1(&io));
            expect(0,"cat keep.txt",fail<=5 ? "old\n" : "new\n");
        } else {
            assert(!os_fat32_mount_v1(&io));
        }
    }
}
int main(int argc,char **argv) {
    uint8_t original_bpb[512];
    format();
    memcpy(original_bpb,image[0],512);
    io.version=2;assert(!os_fat32_mount_v1(&io));io.version=1;
    image[1][488]=0;assert(!os_fat32_mount_v1(&io));image[1][488]=255;
    image[0][13]=2;assert(!os_fat32_mount_v1(&io));image[0][13]=1;
    assert(os_fat32_mount_v1(&io));
    assert(!writes);
    expect(0,"pwd","/\n");
    expect(0,"ls","(empty)\n");
    expect(0,"mkdir /BOX/","");
    expect(1,"cd box","");
    expect(1,"pwd","/BOX\n");
    expect(0,"pwd","/\n");
    expect(0,"rm box","In use.\n");
    expect(1,"write alpha.TxT one  two","");
    expect(0,"cat /BOX/ALPHA.TXT","one  two\n");
    expect(1,"touch alpha.txt","");
    expect(1,"mv alpha.txt beta.txt","");
    expect(1,"cp beta.txt /gamma.txt","");
    expect(1,"cp beta.txt /gamma.txt","Destination exists.\n");
    expect(0,"cat gamma.txt","one  two\n");
    expect(0,"cd BOX/beta.txt/..","Not a directory.\n");
    expect(1,"touch longcommand.txt","Invalid arguments or 8.3 path.\n");
    assert(strstr(cmd(1,"edit beta.txt"), "Append lines"));
    assert(os_fat32_editing_v1(1));
    expect(1,"abc","");
    expect(0,"rm BOX/BETA.TXT","In use.\n");
    expect(0,"cat BOX/BETA.TXT","one  two\n");
    expect(1,":p","one  two\nabc\n");
    expect(1,":q","Edit cancelled.\n");
    expect(1,"cat beta.txt","one  two\n");
    cmd(1,"edit beta.txt");
    expect(1,":clear","");
    char line[128];memset(line,'a',127);line[127]=0;
    for (unsigned i=0;i<8;++i) expect(1,line,"");
    expect(1,"x","FAT32 DATA size or depth limit reached.\n");
    expect(1,":wq","Saved to FAT32 DATA.\n");
    assert(strlen(cmd(1,"cat beta.txt"))==1024);
    expect(1,"mv beta.txt /done.txt","");
    expect(1,"ls","(empty)\n");
    expect(0,"mv BOX BOX2","");
    expect(1,"pwd","/BOX2\n");
    expect(1,"cd ..","");
    expect(0,"rm BOX2","");
    assert(strstr(cmd(0,"df"),"FAT32 DATA /  4 "));
    assert(os_fat32_mount_v1(&io)); /* Simulate restarting with disk unchanged. */
    assert(strlen(cmd(0,"cat DONE.TXT"))==1024);
    expect(1,"cat gamma.txt","one  two\n");
    assert(!memcmp(original_bpb,image[0],512) && !memcmp(image[0],image[6],512));
    assert(!memcmp(image[1],image[7],512));
    assert(!memcmp(image+RESERVED,image+RESERVED+FAT,512*FAT));
    if(argc > 1) {
        FILE *out=fopen(argv[1],"wb");
        assert(out && fwrite(image,512,N,out)==N && !fclose(out));
    }
    // Inject a duplicate cluster alias into two otherwise valid FAT entries.
    unsigned first_nonempty=0;
    for(unsigned i=0;i<16;++i)
        if(image[ROOT][i*32]=='D')first_nonempty=i;
    assert(image[ROOT][first_nonempty*32]=='D');
    unsigned vacant=0;
    while(image[ROOT][vacant*32]!=0 && image[ROOT][vacant*32]!=0xe5)++vacant;
    assert(vacant<16 && vacant!=first_nonempty);
    memcpy(image[ROOT]+32*vacant,image[ROOT]+32*first_nonempty,32);
    image[ROOT][32*vacant]='R';
    assert(!os_fat32_mount_v1(&io));
    image[ROOT][32*vacant]=0xe5;

    unsigned first=image[ROOT][first_nonempty*32+26] | (unsigned)image[ROOT][first_nonempty*32+27]<<8;
    assert(first>=3 && g32(image[RESERVED]+4*first)<0x0ffffff8u);
    set_fat(first,first);
    assert(!os_fat32_mount_v1(&io)); /* Reject stored FAT cycle. */

    format();assert(os_fat32_mount_v1(&io));
    for(unsigned i=0;i<16;++i) {
        char name[16];
        snprintf(name,sizeof name,"touch F%u",i);
        expect(0,name,"");
    }
    expect(0,"touch extra","FAT32 DATA directory or disk full.\n");
    expect(0,"rm F8","");
    expect(0,"touch extra","");
    assert(os_fat32_mount_v1(&io));
    read_error=true;
    expect(0,"ls","FAT32 DATA damaged or I/O failed; offline.\n");
    assert(!os_fat32_mount_v1(&io));
    fault_paths();
    puts("FAT32: persistence, layout, directory, editor, limits, corruption and 9 fault boundaries passed.");
}
