from pathlib import Path
src=Path('src/arch/x86_64/installed/console.c').read_text()
i=src.index('static bool retire(void) {')
j=src.index('static bool current(',i)
print(r'''
#include <assert.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
enum { OS_CONSOLE_ISOLATE=0, OS_CONSOLE_SECRET=2, CONTROL=7 };
static struct { bool active,lost,attempted; unsigned phase; uint64_t terminal; int screen,text; } dev;
static unsigned context_calls,guard,ung,proof,port,drain_calls,screen_owner,scan,paints,hides,clears,decoder,panics;
static bool bsp,preempt_ok,enable_ok,irq_exact,scan_exact,display_exact,written,visible;
static bool os_scheduler_service_context_v1(void){++context_calls;return bsp;}
static bool os_preempt_disable_v1(void){++guard;return preempt_ok;}
static bool os_preempt_enable_v1(void){++ung;return enable_ok;}
static void os_panic(const char *msg){assert(msg);++panics;}
static void reset_decoder(void){assert(guard==1 && !ung);++decoder;dev.phase=OS_CONSOLE_ISOLATE;}
static bool exclusive(void){assert(guard==1 && !ung);++proof;return irq_exact;}
static bool send(int bus,int value){assert(bus==CONTROL && (value==0xad || value==0xa7) && irq_exact);++port;return written;}
static bool drain(void){assert(irq_exact);++drain_calls;return written;}
static bool os_log_scanout_owned_v1(const int *screen){assert(screen==&dev.screen);++screen_owner;return scan_exact;}
static bool display_live(void){assert(scan_exact);++scan;return display_exact;}
static void paint(unsigned phase){assert(phase==OS_CONSOLE_ISOLATE && scan_exact && display_exact);++paints;}
static void os_text_hide(int *text){assert(text==&dev.text);++hides;visible=false;}
static void os_text_clear(int *text){assert(text==&dev.text && !visible);++clears;}
static void reset(void) {
 dev.active=true;dev.lost=false;dev.attempted=true;dev.terminal=83;dev.phase=OS_CONSOLE_SECRET;
 bsp=preempt_ok=enable_ok=written=visible=true;
 irq_exact=scan_exact=display_exact=false;
 context_calls=guard=ung=proof=port=drain_calls=screen_owner=scan=paints=hides=clears=decoder=panics=0;
}
''')
print(src[i:j])
print(r'''
static void denied(unsigned context,unsigned hold) {
 os_x86_installed_console_retire_v1();
 assert(context_calls==context && guard==hold && !ung && !proof && !screen_owner &&
        !decoder && !port && !drain_calls && !scan && !paints && !clears && !panics);
 assert(dev.terminal==83 && dev.phase==OS_CONSOLE_SECRET);
}
int main(void) {
 unsigned cases=0;
 reset();dev.active=false;dev.attempted=false;denied(0,0);++cases;
 reset();dev.active=false;dev.lost=true;denied(0,0);++cases;
 reset();dev.lost=true;denied(0,0);++cases;
 reset();bsp=false;denied(1,0);++cases;
 reset();preempt_ok=false;denied(1,1);++cases;
 reset();dev.phase=OS_CONSOLE_ISOLATE;
 os_x86_installed_console_retire_v1();
 assert(!dev.active&&dev.lost&&dev.terminal==0&&dev.attempted);
 assert(guard==1 && ung==1 && context_calls==1 && !proof && !decoder && !screen_owner &&
        !scan && !port && !drain_calls && !paints && !clears && !panics);
 os_x86_installed_console_retire_v1();assert(context_calls==1&&guard==1);++cases;
 for(unsigned flag=0;flag<16;++flag) {
    reset();irq_exact=flag&1;scan_exact=flag&2;display_exact=flag&4;written=flag&8;
    os_x86_installed_console_retire_v1();
    const bool screen_exact=scan_exact&&display_exact;
    assert(dev.phase==OS_CONSOLE_ISOLATE && !dev.active && dev.lost && dev.terminal==0 && dev.attempted);
    assert(context_calls==1&&guard==1&&ung==1&&proof==1&&decoder==1&&screen_owner==1&&!panics);
    assert(port==(irq_exact?2u:0u)&&drain_calls==(irq_exact?1u:0u));
    assert(scan==(scan_exact?1u:0u)&&paints==(screen_exact?1u:0u));
    assert(clears==(screen_exact?0u:1u)&&hides==(screen_exact?0u:1u));
    os_x86_installed_console_retire_v1();
    assert(guard==1&&ung==1&&context_calls==1&&decoder==1);
    ++cases;
 }
 reset();dev.phase=OS_CONSOLE_ISOLATE;enable_ok=false;
 os_x86_installed_console_retire_v1();
 assert(!dev.active&&dev.lost&&!dev.terminal&&ung==1&&panics==1&&!proof&&!paints);++cases;
 printf("PASS protected console retirement: %u inert cases\n",cases);
}
''')
