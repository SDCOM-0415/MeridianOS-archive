#define _GNU_SOURCE
#include <assert.h>
#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <string.h>
#include <stdlib.h>
#include <sys/mman.h>
#include <time.h>
#include <unistd.h>
enum { BYTES=512, MAX=64, N=MAX*BYTES, EXTRA=4096 };
#include "helper.h"
static uint8_t a[N+2*EXTRA],b[N+2*EXTRA],before[N+2*EXTRA];
static uint32_t state=1;
static uint8_t rnd(void){state=state*1664525u+1013904223u;return state>>24;}
static void caps(void){
 size_t n=0;
 for(size_t i=0; i<sizeof(a);i++)a[i]=before[i]=rnd();
 for(unsigned blocks=0;blocks<=MAX;blocks++)
 for(unsigned from=0;from<8;from++)
 for(unsigned to=0;to<8;to++){
   memset(b,0xa5,sizeof(b));
   unsigned l=EXTRA+to, r=l+blocks*BYTES;
   copy_payload(b+l,a+EXTRA+from,blocks);
   assert(!memcmp(before,a,sizeof(a)));
   assert(!memcmp(b+l,a+EXTRA+from,blocks*BYTES));
   for(unsigned j=0;j<l;j++) assert(b[j]==0xa5);
   for(unsigned j=r;j<sizeof b;j++) assert(b[j]==0xa5);
   ++n;
 }
 printf("offsets 0..7 x 0..7, whole sectors 0..64, canary and read-only source: %zu passed\n",n);
}
static void ends(void){
 long pagesize=sysconf(_SC_PAGESIZE);
 assert(pagesize==EXTRA);
 const size_t size=N+2*EXTRA;
 uint8_t *x=mmap(NULL,size,PROT_NONE,MAP_PRIVATE|MAP_ANONYMOUS,-1,0);
 uint8_t *y=mmap(NULL,size,PROT_NONE,MAP_PRIVATE|MAP_ANONYMOUS,-1,0);
 assert(x!=MAP_FAILED && y!=MAP_FAILED);
 assert(!mprotect(x+EXTRA,N,PROT_READ|PROT_WRITE));
 assert(!mprotect(y+EXTRA,N,PROT_READ|PROT_WRITE));
 for(size_t i=0;i<N;i++)x[EXTRA+i]=rnd();
 assert(!mprotect(x+EXTRA,N,PROT_READ));
 size_t n=0;
 for(unsigned blocks=1;blocks<=MAX;blocks++)
 for(unsigned side=0;side<4;side++){
  const unsigned off=N-blocks*BYTES;
  const unsigned u=EXTRA+((side&1)?off:0),v=EXTRA+((side&2)?off:0);
  memset(y+EXTRA,0xcc,N);
  copy_payload(y+v,x+u,blocks);
  assert(!memcmp(y+v,x+u,blocks*BYTES)); ++n;
 }
 assert(!munmap(x,size) && !munmap(y,size));
 printf("source read-only; PROT_NONE guards on both sides for 1..64 sectors: %zu passed\n",n);
}
#ifdef BENCH
void *mrd_old_copy(void *,const void *,size_t);
__attribute__((noinline)) static void new_copy(uint8_t *dst, const uint8_t *src, unsigned n) {copy_payload(dst,src,n);}
static uint64_t stamp(void){struct timespec t;assert(!clock_gettime(CLOCK_THREAD_CPUTIME_ID,&t));return t.tv_sec*1000000000ull+t.tv_nsec;}
static volatile uint64_t used;
static uint64_t work(int which,unsigned n){
 unsigned i=0,loops=4194304/(BYTES*n);
 uint64_t t=stamp();
 if(which)for(i=0;i<loops;i++)new_copy(b+7,a+1,n);
 else for(i=0;i<loops;i++)mrd_old_copy(b+7,a+1,n*BYTES);
 t=stamp()-t;
 used+=b[7+((loops*9+state)%(n*BYTES))];
 assert(!memcmp(b+7,a+1,n*BYTES));
 return t;
}
static int cmp(const void *a0,const void *b0){uint64_t r=*(const uint64_t *)a0, s=*(const uint64_t *)b0;return (r>s)-(r<s);}
static void temporal(void) {
 unsigned blocks[]={1,8,32,64};
 for(unsigned i=0;i<4;i++){
  uint64_t t[2][15];unsigned n=blocks[i];
  (void)work(0,n); (void)work(1,n);
  for(unsigned j=0;j<15;j++){unsigned first=j&1; t[first][j]=work(first,n); t[1-first][j]=work(1-first,n);}
  for(unsigned k=0;k<2;k++)qsort(t[k],15,sizeof(uint64_t),cmp);
  printf("sectors=%u 4 MiB CPU ns, median of 15 old=%lu new=%lu old[min,max]=[%lu,%lu] new[min,max]=[%lu,%lu]\n",
     n,(unsigned long)t[0][7],(unsigned long)t[1][7],(unsigned long)t[0][0],(unsigned long)t[0][14],(unsigned long)t[1][0],(unsigned long)t[1][14]);
 }
}
#endif
int main(void){
 caps();ends();
#ifdef BENCH
 temporal();
#endif
 return 0;
}
