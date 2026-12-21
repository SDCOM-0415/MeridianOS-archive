/* Constrained host fixture: production Shell editor callback, resolver and
 * both Rust filesystems, fake module registry and RAM-only block device. */
#include <assert.h>
#include <stdio.h>
#include <string.h>
#include <os/module_services.h>
#include <os/shell.h>
#include <os/shell_files.h>
#include <os/ramfs.h>
#include <os/fat32.h>

static bool fat, tools = true;
static const struct os_files_module_v1 fs[] = {
    {{1,sizeof *fs},false,os_ramfs_open_v1,os_ramfs_editing_v1,os_ramfs_cancel_v1,
     os_ramfs_command_v1,os_ramfs_read_dir_v1},
    {{1,sizeof *fs},true,os_fat32_open_v1,os_fat32_editing_v1,os_fat32_cancel_v1,
     os_fat32_command_v1,os_fat32_read_dir_v1}
};
bool os_module_active_v1(uint32_t id) { return tools || id != OS_MOD_TOOLS; }
int os_module_acquire_v1(uint32_t id,uint32_t version,uint32_t size,struct os_module_ref_v1 *out) {
    if (id != (fat ? OS_MOD_FAT32 : OS_MOD_RAMFS)) return OS_MODULE_MISSING;
    assert(version==1 && size==sizeof *fs);
    *out=(struct os_module_ref_v1){&fs[fat].abi,1};
    return OS_MODULE_OK;
}
int os_module_release_v1(uint64_t token) { (void)token; return OS_MODULE_OK; }

static unsigned char media[OS_DATA_PARTITION_SECTORS][512];
static unsigned writes, flushes;
static bool device(uint64_t *sectors) { *sectors=OS_DATA_PARTITION_SECTORS; return true; }
static bool read_block(uint32_t n, void *block) {
    assert(n<OS_DATA_PARTITION_SECTORS);
    memcpy(block,media[n],512); return true;
}
static bool write_block(uint32_t n,const void *block) {
    assert(n>=32 && n<OS_DATA_PARTITION_SECTORS);
    ++writes; memcpy(media[n],block,512); return true;
}
static bool flush(void) { ++flushes; return true; }
static void put32(unsigned char *p, uint32_t x) {
    for (unsigned i=0;i<4;i++) p[i]=(unsigned char)(x>>(8*i));
}
static void mount_fake_volume(void) {
    static const struct os_data_io_v1 io={1,sizeof io,device,read_block,write_block,flush};
    unsigned char *b=media[0], *f=media[1];
    b[12]=2; b[13]=1; b[14]=32; b[16]=2; b[21]=0xf8;
    put32(b+32,OS_DATA_PARTITION_SECTORS); put32(b+36,1024); b[44]=2;
    b[48]=1; b[50]=6; memcpy(b+67,"MRDD",4); b[510]=0x55; b[511]=0xaa;
    put32(f,0x41615252); put32(f+484,0x61417272); put32(f+488,UINT32_MAX);
    put32(f+492,UINT32_MAX); put32(f+508,0xaa550000);
    memcpy(media[7],f,512);
    put32(media[32],0x0ffffff8); put32(media[32]+4,0x0fffffff);
    put32(media[32]+8,0x0fffffff); memcpy(media[1056],media[32],512);
    assert(os_fat32_mount_v1(&io));
}

static struct os_tty tty[2];
static struct os_shell shell[2];
static char output[4096];
static size_t nout;
static unsigned checks;
static void capture(void *ctx, char ch) {
    (void)ctx;
    assert(nout+1<sizeof output); output[nout++]=ch; output[nout]=0;
}
static void dump(void *ctx, const char *s, size_t n) {
    (void)ctx;
    while (n--) capture(NULL,*s++);
}
static void cmd(const char *line) {
    nout=0; output[0]=0;
    assert(os_shell_files_command_v1(0,line,strlen(line),1,dump,NULL));
    if (output[0]) fprintf(stderr,"command %s: %s\n",line,output);
    assert(!output[0]);
}
static void check(unsigned index, const char *before, unsigned cursor,
                  const char *after, unsigned end, const char *list) {
    const unsigned w=writes, f=flushes;
    nout=0; output[0]=0;
    assert(strlen(before)<OS_TTY_LINE_MAX);
    struct os_tty_line_v1 l={.length=strlen(before),.cursor=cursor};
    strcpy(l.bytes,before);
    bool redraw=tty[index].editor(tty[index].client,OS_TTY_COMPLETE,&l) == OS_TTY_REPRINT;
    assert(w==writes && f==flushes);
    if (l.length!=strlen(after) || strcmp(l.bytes,after) || end!=l.cursor ||
        redraw!=(list!=NULL) || (list && !strstr(output,list)) || (!list && output[0])) {
        fprintf(stderr,"input=[%s]@%u expected=[%s]@%u got=[%s]@%u output=[%s]\n",
                before,cursor,after,end,l.bytes,l.cursor,output);
        assert(0);
    }
    ++checks;
}
#define one(x,y) check(0,x,strlen(x),y,strlen(y),NULL)
#define nop(x) one(x,x)
#define multi(x,items) check(0,x,strlen(x),x,strlen(x),items)
static void visit(void *ctx,const char *name,size_t len,bool dir,bool fold) {
    (void)ctx; (void)dir;
    assert(name && len && fold==fat);
    assert(!os_shell_files_read_dir_v1(0,".",1,visit,NULL));
    ++checks;
}
int main(int argc,char **argv) {
    fat=argc==2 && !strcmp(argv[1],"fat");
    if (fat) mount_fake_volume();
    assert(os_shell_files_init_v1());
    for (unsigned i=0;i<2;++i) {
        assert(os_tty_init(&tty[i],capture,NULL));
        assert(os_shell_init(&shell[i],&tty[i],i));
    }
    one("ver","version"); one("  hel","  help"); one("help mk","help mkdir");
    multi("c","clear"); assert(strstr(output,"cd  cat") && strstr(output,"cp"));
    multi("","help  version"); assert(strstr(output,"tty  echo  raw"));
    nop("not-a-command"); nop("lang A"); nop("help mkdir A"); nop("ver\033"); nop("he\a");
    check(0,"hep",2,"help",4,NULL); check(0,"ca ST",2,"cat ST",3,NULL);
    check(0,"caBAD ST",2,"caBAD ST",2,NULL);
    tools=false; nop("ver"); nop("help ver"); tools=true;
    shell[0].install_mode=1; nop("ver"); shell[0].install_mode=0;
    cmd("touch ALPHA.TXT"); cmd("touch STONE.TXT"); cmd("touch STORM.TXT");
    cmd("mkdir LAB"); cmd("write LAB/NOTE.TXT contents");
    one("cat ALP","cat ALPHA.TXT"); one("cat alp",fat?"cat ALPHA.TXT":"cat alp");
    one("cd LA","cd LAB/"); one("cd ","cd LAB/");
    one("cat LAB/NO","cat LAB/NOTE.TXT"); one("cat /LAB/NO","cat /LAB/NOTE.TXT");
    one("ls ./LAB/../AL","ls ./LAB/../ALPHA.TXT");
    one("cp ALPHA.TXT LA","cp ALPHA.TXT LAB/");
    one("  mv  ALPHA.TXT   LA","  mv  ALPHA.TXT   LAB/");
    one("rm AL","rm ALPHA.TXT"); one("touch AL","touch ALPHA.TXT");
    one("edit AL","edit ALPHA.TXT"); one("mkdir LA","mkdir LAB/");
    nop("cat NOWHERE/../AL"); nop("cat ALPHA.TXT/../ST");
    nop("write ALPHA.TXT AL"); nop("pwd AL"); nop("echo AL"); nop("cd AL");
    nop("cp ALPHA.TXT LAB AL"); nop("df LAB");
    check(0,"write AL text",8,"write ALPHA.TXT text",15,NULL);
    check(0,"ls LA/NOTE.TXT",5,"ls LAB/NOTE.TXT",7,NULL);
    check(0,"cat AL.TXT",6,"cat ALPHA.TXT",13,NULL);
    multi("cat ST","STONE.TXT  STORM.TXT");
    char prior[4096]; strcpy(prior,output);
    multi("cat ST","STONE.TXT  STORM.TXT"); assert(!strcmp(prior,output));
    cmd("cd LAB"); one("cat NO","cat NOTE.TXT"); nop("cat AL");
    one("cat ../AL","cat ../ALPHA.TXT");
    check(1,"cat AL",6,"cat ALPHA.TXT",13,NULL);
    check(1,"cat NO",6,"cat NO",6,NULL);
    assert(os_shell_files_read_dir_v1(0,".",1,visit,NULL));
    assert(!os_shell_files_read_dir_v1(0,".",1,NULL,NULL));
    assert(!os_shell_files_read_dir_v1(0,NULL,1,visit,NULL));
    assert(!os_shell_files_read_dir_v1(0,".\0",2,visit,NULL));
    assert(!os_shell_files_read_dir_v1(2,".",1,visit,NULL));
    assert(!os_shell_files_read_dir_v1(0,".",128,visit,NULL));
    assert(!os_shell_files_read_dir_v1(0,"NOTE.TXT",8,visit,NULL));
    assert(os_shell_files_command_v1(0,"edit A",6,1,dump,NULL));
    nop("ver"); assert(!os_shell_files_read_dir_v1(0,".",1,visit,NULL));
    os_shell_files_cancel_v1(0);
    cmd("cd /");
    char full[128], exact[128];
    memset(full,' ',sizeof full); strcpy(full+124,"ver"); nop(full);
    strcpy(full+120,"ver"); memset(exact,' ',sizeof exact); strcpy(exact+120,"version"); one(full,exact);
    if (fat) {
        /* Corrupt the second entry: ALPHA looks unique, but this scan failed. */
        media[2080][32+11]=0x0f;
        nop("cat AL"); nop("cat ST");
        assert(!os_shell_files_read_dir_v1(0,".",1,visit,NULL));
    } else {
        char buf[48];
        for (unsigned i=0;i<27;i++) {
            snprintf(buf,sizeof buf,"mkdir F%030u",i); cmd(buf);
        }
        multi("ls F","F000000000000000000000000000000/");
        assert(strstr(output,"F000000000000000000000000000026/"));
        unsigned dirs=0;
        for (char *p=output;*p;++p) if (*p=='/') ++dirs;
        assert(dirs==27);
    }
    printf("%s: PASS (%u editor/iteration checks; stable repeated list, no device writes or flushes on Tab)\n",
           fat?"FAT32":"RAMFS",checks);
}
