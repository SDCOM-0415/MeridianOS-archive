/* Real default IRQ registry. Synthetic HAL models logical routing/masking
 * only; no controller, interrupt hardware, process authorization or DMA. */
#include <assert.h>
#include <stdio.h>
#include <string.h>
#include <os/irq.h>

static bool enabled, draining;
static uint32_t route[OS_IRQ_LINES_V1];
static unsigned calls, eoi, binds, releases;
static unsigned pit, keyboard, a, b;

bool os_arch_irq_lock_v1(void)
{
    bool previous=enabled;
    enabled=false;
    return previous;
}
void os_arch_interrupts_enable_v1(void) { assert(!enabled); enabled=true; }

uint32_t os_arch_irq_vector_v1(uint32_t line) { return line<OS_IRQ_LINES_V1 ? 32+line : UINT32_MAX; }
uint32_t os_arch_irq_pool_v1(uint32_t line,uint32_t *base)
{
    *base=64;
    return line ? 15u : 0;
}
bool os_arch_irq_bind_v1(uint32_t line,uint32_t vector)
{
    assert(!enabled && line<OS_IRQ_LINES_V1 && !route[line]);
    route[line]=vector;
    ++binds;
    return true;
}
bool os_arch_irq_unbind_v1(uint32_t line,uint32_t vector)
{
    assert(!enabled && line<OS_IRQ_LINES_V1 && route[line]==vector);
    if (draining) return false;
    route[line]=0;
    ++releases;
    return true;
}

static bool irq(uint32_t line)
{
    assert(enabled && line<OS_IRQ_LINES_V1);
    enabled=false;
    assert(os_irq_resolve_v1(route[line])==line);
    bool handled=os_irq_dispatch_v1(line);
    assert(!enabled);
    ++eoi; /* Observer only; real HAL/EOI is not executing here. */
    enabled=true;
    return handled;
}

static uint32_t fixed(void *owner,uint32_t line)
{
    assert(!enabled && ((owner==&pit && line==0) || (owner==&keyboard && line==1)));
    ++*(unsigned *)owner;
    ++calls;
    return OS_IRQ_HANDLED;
}
static uint32_t defer(void *owner,uint32_t line)
{
    assert(owner==&a && line==3 && !enabled);
    ++calls;
    return OS_IRQ_DEFER;
}
static uint32_t share(void *owner,uint32_t line)
{
    assert(owner==&b && line==3 && !enabled);
    ++b;
    ++calls;
    return OS_IRQ_HANDLED;
}
static void run(void *owner,uint32_t line)
{
    assert(owner==&a && line==3 && enabled);
    if (!++a) assert(0);
    /* A new normally acknowledged IRQ during work requests another turn;
     * it must survive clearing the running bit. */
    if (a==1) { assert(irq(3)); assert(!os_irq_poll_v1()); }
}

int main(void)
{
    enabled=true;
    uint64_t t=os_irq_claim_v1(0,0,&pit,fixed,NULL);
    uint64_t k=os_irq_claim_v1(1,0,&keyboard,fixed,NULL);
    assert(t && k && t!=k && route[0]==32 && route[1]==64 && enabled);
    for(unsigned i=0;i<1024;++i) {
        assert(irq(i%2));
        assert(!os_irq_poll_v1());
    }
    assert(pit==512 && keyboard==512 && eoi==1024);
    uint64_t x=os_irq_claim_v1(3,OS_IRQ_SHARED,&a,defer,run);
    uint64_t y=os_irq_claim_v1(3,OS_IRQ_SHARED,&b,share,NULL);
    assert(x && y && route[3]==65);
    assert(irq(3) && irq(3));
    struct os_irq_info_v1 i;
    assert(os_irq_query_v1(3,&i) && i.pending==1 && i.owners==2);
    assert(!os_irq_release_v1(3,&a,x)); /* pending: legitimate retry later */
    assert(os_irq_poll_v1() && a==1 && b==3);
    assert(os_irq_query_v1(3,&i) && i.pending==1);
    assert(os_irq_poll_v1() && a==2 && !os_irq_poll_v1());
    assert(os_irq_release_v1(3,&a,x) && route[3]==65);
    draining=true;
    assert(!os_irq_release_v1(3,&b,y) && route[3]==65);
    draining=false;
    assert(os_irq_release_v1(3,&b,y) && !route[3]);
    assert(os_irq_release_v1(1,&keyboard,k) && os_irq_release_v1(0,&pit,t));
    assert(binds==3 && releases==3 && calls==1030 && eoi==1027);
    printf("PASS IRQ registry direct=1024 shared=3 deferred_work=2 mask_retry=1 binds=%u releases=%u\n",binds,releases);
}
