#include <assert.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/wait.h>
#include <unistd.h>
#include <os/boot.h>
#include <os/memory.h>

#define LOW UINT64_C(0x00100000)
#define HIGH (UINT64_C(1) << 32)
#define PAGE(n) ((n) * OS_PAGE_SIZE)

static void *page_map(uint64_t base, size_t bytes) {
    void *want = (void *)(uintptr_t)base;
    assert(mmap(want, bytes, PROT_READ|PROT_WRITE, MAP_PRIVATE|MAP_ANONYMOUS|MAP_FIXED_NOREPLACE, -1, 0) == want);
    return want;
}

static struct os_boot_info info(const struct os_memory_descriptor *map, size_t n) {
    return (struct os_boot_info){
        .memory_map=map, .descriptor_count=n,
        .image_base=LOW+PAGE(1), .image_size=PAGE(1),
        .framebuffer={.base=HIGH+PAGE(3)+3,.size=PAGE(1)}
    };
}

static void zones(void) {
    struct os_memory_descriptor map[] = {
        {LOW, 5, OS_MEMORY_AVAILABLE}, {HIGH, 6, OS_MEMORY_AVAILABLE},
        {HIGH+PAGE(1), 1, OS_MEMORY_RESERVED},
        {LOW+PAGE(4), 1, OS_MEMORY_RESERVED},
        {OS_MEMORY_PHYSICAL_LIMIT_V1-PAGE(1), 2, OS_MEMORY_AVAILABLE},
    };
    struct os_boot_info boot = info(map, sizeof map/sizeof *map);
    assert(os_memory_init(&boot));
    assert(!os_memory_init(&boot));
    assert(os_pages_total()==7);
    uint64_t start=0,end;
    uint64_t ranges[][2]={{LOW,LOW+PAGE(1)},{LOW+PAGE(2),LOW+PAGE(4)},
        {HIGH,HIGH+PAGE(1)},{HIGH+PAGE(2),HIGH+PAGE(3)},{HIGH+PAGE(5),HIGH+PAGE(6)},
        {OS_MEMORY_PHYSICAL_LIMIT_V1-PAGE(1),OS_MEMORY_PHYSICAL_LIMIT_V1}};
    for(size_t i=0;i<sizeof ranges/sizeof *ranges;i++) {
        assert(os_next_ram_range(&start,&end) && start==ranges[i][0] && end==ranges[i][1]);
        start=end;
    }
    assert(!os_next_ram_range(&start,&end));

    assert(os_page_table_alloc()==LOW);
    assert(!os_page_free(LOW));
    uint64_t l1=os_page_alloc(),l2=os_page_alloc();
    assert(l1==LOW+PAGE(2) && l2==LOW+PAGE(3));
    assert(os_page_alloc()==0 && os_page_table_alloc()==0 && os_pages_free()==4);
    os_memory_identity_ready_v1();
    assert(os_page_table_alloc()==0);
    assert(os_page_alloc()==HIGH);
    assert(os_page_alloc()==HIGH+PAGE(2));
    assert(os_page_alloc()==HIGH+PAGE(5));
    uint64_t last = os_page_alloc();
    assert(last==OS_MEMORY_PHYSICAL_LIMIT_V1-PAGE(1));
    assert(os_page_alloc()==0 && os_pages_free()==0);
    assert(!os_page_free(last+1) && !os_page_free(HIGH+PAGE(3)));
    assert(os_page_free(last) && !os_page_free(last) && os_page_alloc()==last);
    assert(os_page_free(l1) && os_page_table_alloc()==l1);
}

static void selftest(void) {
    struct os_memory_descriptor map[] = {{LOW,121,OS_MEMORY_AVAILABLE},{HIGH,10,OS_MEMORY_AVAILABLE}};
    page_map(LOW, PAGE(121));
    page_map(HIGH, PAGE(10));
    struct os_boot_info boot=info(map,2);
    assert(os_memory_init(&boot));
    uint64_t free0 = os_pages_free();
    os_memory_identity_ready_v1();
    assert(os_memory_test() && os_pages_free()==free0);
    assert(*(uint64_t *)(uintptr_t)HIGH == UINT64_C(0x61fa));
}

static void malformed(void) {
    struct os_memory_descriptor bad[]={{LOW,2,OS_MEMORY_AVAILABLE},{UINT64_MAX & ~UINT64_C(4095),1,OS_MEMORY_RESERVED}};
    struct os_boot_info boot=info(bad,2);
    assert(!os_memory_init(&boot));
    assert(os_pages_total()==0 && os_pages_free()==0 && !os_page_alloc());
    bad[1].physical_start=HIGH+1;
    assert(!os_memory_init(&boot));
    bad[1].physical_start=HIGH;
    bad[1].pages=0;
    assert(!os_memory_init(&boot));
    bad[1].pages=1;
    assert(os_memory_init(&boot) && os_pages_total()==1);
}

int main(void) {
    struct {char const *name; void (*func)(void);} const suite[]={
        {"physical holes, overlap, split, exhaustion/reuse, bootstrap no-high",zones},
        {"mapped high-frame canary and low heap integrity",selftest},
        {"malformed descriptor rejected before any allocator mutation",malformed}
    };
    for(size_t i=0;i<sizeof suite/sizeof *suite;i++){
        pid_t pid=fork();
        assert(pid>=0);
        if(!pid){suite[i].func(); _exit(0);}
        int w;
        assert(waitpid(pid,&w,0)==pid && WIFEXITED(w) && !WEXITSTATUS(w));
        puts(suite[i].name);
    }
}
