#include <assert.h>
#include <stdio.h>
#include <os/early.h>

int main(int argc, char **argv)
{
    uint8_t data[8193];
    assert(argc == 5);
    for (int i=1;i<argc;i++) {
        FILE *file=fopen(argv[i],"rb");
        assert(file);
        size_t n=fread(data,1,sizeof data,file);
        assert(!ferror(file) && feof(file) && n>0 && n<=8192);
        assert(!fclose(file));
        struct os_early_plan_v1 plan=os_early_elf_plan_v1(data,n);
        assert(plan.count==2 && plan.pages==2 && plan.loads[0].flags==4 &&
               plan.loads[1].flags==5 && plan.entry>=plan.loads[1].address &&
               plan.entry-plan.loads[1].address<plan.loads[1].file_bytes);
        assert(!os_early_elf_plan_v1(data,n-1).count);
        printf("ELF %s bytes=%zu R/RX pages=2 truncated=rejected\n",argv[i],n);
    }
}
