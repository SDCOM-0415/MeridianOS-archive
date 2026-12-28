/* Inspect only generated input files; no target execution or mapping. */
#include <os/early.h>
#include <assert.h>
#include <stdio.h>
int main(int argc, char **argv)
{
    static uint8_t data[OS_EARLY_MAX_BYTES];
    assert(argc == 2);
    FILE *f = fopen(argv[1], "rb");
    assert(f);
    size_t n = fread(data, 1, sizeof data, f);
    assert(feof(f) && !ferror(f) && fclose(f) == 0);
    struct os_early_plan_v1 p = os_early_elf_plan_v1(data, n);
    assert(p.entry && p.pages == 1 && p.count == 1);
    assert(p.loads[0].file_bytes == n && p.loads[0].memory_bytes == n);
    assert(p.loads[0].offset == 0 && p.loads[0].flags == 5);
    assert(p.entry >= p.loads[0].address && p.entry - p.loads[0].address < n);
    printf("actual ELF planner: bytes=%zu 1 page RX OK\n", n);
}
