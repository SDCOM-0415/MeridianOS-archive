#!/bin/bash
set -euo pipefail
ulimit -c 0
cd "$(dirname "$0")/.."
d=$PWD
python3 -B - <<'PY'
from hashlib import sha256
from pathlib import Path
s=Path('qa/drive.c').read_bytes()
assert sha256(s).hexdigest()=='473ad9cd1191d71f8ba87ee6aadabd1b68f36f6328f61f80bd7f885abcddb730'
s=s.decode()
def sub(a,b):
 global s
 assert s.count(a)==1,a
 s=s.replace(a,b)
sub('#include "src/arch/x86_64/virtio_blk.c"',r'''#include <string.h>
#include QA_STORAGE_SOURCE
enum failmode { OK, MAP, UNMAP, SHORT, LONG, STATUS_BAD, ID, INDEX, STALL };
static enum failmode mode;
static unsigned maps, unmaps, sends;
static uint8_t pattern[32768], generated[32768];
static uint64_t now;
uint64_t os_ticks(void){return now++;}
void os_log(const char *s){(void)s;}
''')
sub('static int fd;', '')
i=s.index('void host_drive(')
s=s[:i]+'static void host_drive(void){\n'+s[s.index('    found=1;',i):]
sub('    active=n;', r'''    assert(!memcmp(pattern,unit->sector,sizeof pattern));
    assert(!memcmp(pattern,b.cpu,n));
    for(size_t i=n;i<sizeof scratch;i++)assert(scratch[i]==0xcc);
    ++maps;
    if(mode==MAP)return (struct os_dma_mapping_v1){0};
    active=n;''')
sub('    active=0;return true;', r'''    assert(!memcmp(pattern,unit->sector,sizeof pattern));
    assert(!memcmp(generated,b.cpu,active));
    ++unmaps;
    if(mode==UNMAP)return false;
    active=0;return true;''')
i=s.index('    assert(pread(')
j=s.index('\n}',i)
s=s[:i]+r'''    assert(!memcmp(pattern,unit->sector,sizeof pattern));
    assert(!memcmp(pattern,scratch,active));
    ++sends;
    memcpy(scratch,generated,active);
    if(mode==STALL)return;
    ctl.status=(mode==STATUS_BAD);
    unit->completed->ring[slot].id=(mode==ID);
    unit->completed->ring[slot].length=active+1-(mode==SHORT)+(mode==LONG);
    __atomic_store_n(&unit->completed->index,(uint16_t)(unit->avail->index+(mode==INDEX)),__ATOMIC_RELEASE);'''+s[j:]
s+=r'''
static void fresh(void){
    active=maps=unmaps=sends=0; token=now=0;
    memset(&ctl,0,sizeof ctl); memset(scratch,0xcc,sizeof scratch);
    host_drive();
    memcpy(unit->sector,pattern,sizeof pattern);
}
int main(void){
    for(size_t i=0;i<sizeof pattern;i++){
        pattern[i]=(uint8_t)(i*53u+7u);
        generated[i]=(uint8_t)(pattern[i]^0xa5u);
    }
    unsigned runs=0;
    for(unsigned n=1;n<=64;n++)for(mode=OK;mode<=STALL;mode++){
        fresh(); unsigned bytes=n*512;
        assert(request(131072-n,BLK_IN,n)==(mode==OK));
        assert(maps==1 && sends==(mode!=MAP) && unmaps==(mode==OK||mode==UNMAP));
        assert(!memcmp(unit->sector,mode==OK?generated:pattern,bytes));
        assert(!memcmp(unit->sector+bytes,pattern+bytes,sizeof pattern-bytes));
        for(unsigned i=bytes;i<sizeof scratch;i++)assert(scratch[i]==0xcc);
        if(mode!=OK){
            assert(unit->state==OS_INSTALL_DISK_ERROR && !unit->io && unit->failure);
            assert(!request(1,BLK_IN,1));
            assert(maps==1 && sends==(mode!=MAP) && unmaps==(mode==UNMAP));
            assert(!memcmp(unit->sector,pattern,sizeof pattern));
        }else assert(!unit->failure && !active && unit->io);
        ++runs;
    }
    const unsigned bad[][2]={{0,0},{0,65},{131072,1},{131071,2},{0xffffffffu,64}};
    for(unsigned i=0;i<sizeof bad/sizeof bad[0];i++){
        fresh();assert(!request(bad[i][0],BLK_IN,bad[i][1]));
        assert(!maps&&!unmaps&&!sends&&!memcmp(unit->sector,pattern,sizeof pattern));
        ++runs;
    }
    assert(runs==581);printf("PASS %u: 64 valid; 512 injected map/unmap/short/long/status/id/index/stall faults; 5 bounds; BLK_OUT/FLUSH denied\n",runs);
    return 0;
}
'''
Path('standalone/dma.c').write_text(s)
PY
cd repo
for cc in clang gcc; do
  flags=()
  if [[ $cc = gcc ]];then flags+=(-fsanitize=undefined -fno-sanitize-recover=all);fi
  for v in original candidate;do
    printf '%s %s: ' "$cc" "$v"
    "$cc" -O2 -std=c17 -ffunction-sections -fdata-sections -Wl,--gc-sections -I. -Isrc/arch/x86_64 -Iinclude -Ibuild/generated -Isdk/include \
     -DOS_INSTALLED_SELECTION=1 -DOS_INSTALLED_FIRST=1 -DOS_EXT4_PROBE=1 -DOS_EARLY_ELF=1 -DOS_SHELL_TOOLS=1 -DOS_SHELL_LOCALE=1 -DOS_SHELL_RAMFS=1 -DOS_SHELL_FAT32=1 -DOS_SHELL_INSTALLER=1 \
     "-DQA_STORAGE_SOURCE=\"$d/$v.c\"" "${flags[@]}" "$d/standalone/dma.c" -o "$d/standalone/dma-$cc-$v"
    "$d/standalone/dma-$cc-$v"
  done
done
