from pathlib import Path
s=Path('src/kernel/shell_tools.c').read_text()
start=s.index('#if OS_MODULE_STOP_DIAG && !defined(OS_SHELL_HOST_TEST)\n/* The module registry')
end=s.index('static void print_pci_caps',start)
print(r'''
#include <assert.h>
#include <stdio.h>
#include <string.h>
#include <os/module_services.h>
struct os_shell { char shown[128]; size_t used; };
#if OS_MODULE_STOP_DIAG
static struct os_module_stop_snapshot_v1 supplied;
static unsigned calls;
static int result;
int os_module_stop_snapshot_v1(uint32_t id, struct os_module_stop_snapshot_v1 *out) {
    assert(id==OS_MOD_STORAGE);
    ++calls;
    if(result==OS_MODULE_OK) *out=supplied;
    return result;
}
static void put(struct os_shell *s,const char *t) {
    size_t n=strlen(t);
    assert(n<sizeof(s->shown)-s->used);
    memcpy(s->shown+s->used,t,n+1); s->used+=n;
}
static void decimal(struct os_shell *s,uint64_t n) {
    char t[24]; snprintf(t,sizeof t,"%llu",(unsigned long long)n); put(s,t);
}
#endif
''')
print(s[start:end])
print(r'''
int main(void){
#if OS_MODULE_STOP_DIAG
    static const struct {int result,stop; unsigned id,refs,deps; const char *line;} cases[]={
        {OS_MODULE_OK,OS_MODULE_NOT_ACTIVE,OS_MOD_STORAGE,0,0,"storage-module: registered-inactive refs=0 dependants=0\n"},
        {OS_MODULE_OK,OS_MODULE_PINNED_ERROR,OS_MOD_STORAGE,3,4,"storage-module: pinned refs=3 dependants=4\n"},
        {OS_MODULE_OK,OS_MODULE_BUSY,OS_MOD_STORAGE,0,2,"storage-module: in-use refs=0 dependants=2\n"},
        {OS_MODULE_OK,OS_MODULE_BUSY,OS_MOD_STORAGE,2,0,"storage-module: in-use refs=2 dependants=0\n"},
        {OS_MODULE_OK,OS_MODULE_OK,OS_MOD_STORAGE,0,0,"storage-module: no-registry-blocker refs=0 dependants=0\n"},
        {OS_MODULE_MISSING,OS_MODULE_PINNED_ERROR,OS_MOD_STORAGE,1,1,"storage-module: unknown\n"},
        {OS_MODULE_BUSY,OS_MODULE_PINNED_ERROR,OS_MOD_STORAGE,1,1,"storage-module: unknown\n"},
        {OS_MODULE_NOT_ACTIVE,OS_MODULE_OK,OS_MOD_STORAGE,0,0,"storage-module: unknown\n"},
        {OS_MODULE_OK,OS_MODULE_PINNED_ERROR,OS_MOD_EDU_MSI,0,0,"storage-module: unknown\n"},
        {OS_MODULE_OK,OS_MODULE_INVALID,OS_MOD_STORAGE,0,0,"storage-module: unknown\n"},
        {OS_MODULE_OK,OS_MODULE_BUSY,OS_MOD_STORAGE,OS_MODULE_MAX_REFS+1,0,"storage-module: unknown\n"},
        {OS_MODULE_OK,OS_MODULE_BUSY,OS_MOD_STORAGE,0,OS_MODULE_STOP_DEPENDENTS_V1+1,"storage-module: unknown\n"},
        {OS_MODULE_OK,OS_MODULE_PINNED_ERROR,OS_MOD_STORAGE,OS_MODULE_MAX_REFS,OS_MODULE_STOP_DEPENDENTS_V1,"storage-module: pinned refs=32 dependants=15\n"},
    };
    for(unsigned i=0;i<sizeof cases/sizeof *cases;++i){
        result=cases[i].result;
        supplied=(struct os_module_stop_snapshot_v1){.id=cases[i].id,.stop_status=cases[i].stop,
            .ref_count=cases[i].refs,.dependent_count=cases[i].deps,.dependent_ids={999}};
        struct os_shell s={0};
        print_storage_module(&s);
        assert(!strcmp(s.shown,cases[i].line)&&calls==i+1);
    }
    puts("PASS: 13 storage module footer cases, no control entry");
#else
    puts("PASS: footer compiled out");
#endif
}
''')
