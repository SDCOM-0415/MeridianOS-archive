// Pure public metadata, no disk or session. Synthetic labels are not principals.
#include <assert.h>
#include <stdio.h>
#include <string.h>
#include <os/accounts.h>
#include <os/module_services.h>

typedef struct os_account_name_v1 Name;
typedef struct os_accounts_proposal_v1 Proposal;
typedef struct os_accounts_query_v1 Query;
typedef struct os_accounts_entry_v1 Entry;
typedef struct os_accounts_head_v1 Head;
typedef struct os_accounts_module_v1 Directory;
_Static_assert(sizeof(Name)==24 && sizeof(Proposal)==536 && sizeof(Query)==40 &&
               sizeof(Entry)==48 && sizeof(Head)==24 && sizeof(Directory)==32, "v1 layout");
extern bool os_accounts_init_v1(void *, const struct os_module_iface_v1 *const *, size_t);
extern void os_accounts_fini_v1(void *);
extern Head os_accounts_head_v1(void);
extern uint32_t os_accounts_replace_v1(Proposal);
extern Entry os_accounts_lookup_v1(Query);
extern uint32_t components(const uint8_t *, size_t, const uint8_t *, size_t);

static const Directory table = {
    {OS_MODULE_ABI_V1, sizeof(Directory)},
    os_accounts_head_v1, os_accounts_replace_v1, os_accounts_lookup_v1
};
static const struct os_module_desc_v1 module = {
    .version=OS_MODULE_ABI_V1, .size=sizeof module, .id=OS_MOD_ACCOUNTS,
    .iface=&table.abi, .init=os_accounts_init_v1, .fini=os_accounts_fini_v1
};
static const Directory *api;
static struct os_module_ref_v1 ref;
static uint64_t gen;
static unsigned accepted, rejected, lookups, stale;
static Proposal live;
static void verify(const Proposal *p);

static void acquire(void) {
    assert(os_module_acquire_v1(module.id,1,sizeof table,&ref) == OS_MODULE_OK);
    assert(ref.iface == &table.abi);
    api = (const Directory *)ref.iface;
    live = (Proposal){0};
    Head h = api->head();
    assert(h.status == OS_ACCOUNTS_OK && h.generation > gen);
    assert(!h.accounts && !h.groups && !h.reserved);
    gen = h.generation;
}

static void stop(void) {
    assert(os_module_stop_v1(module.id) == OS_MODULE_BUSY);
    assert(api->head().generation == gen);
    assert(os_module_release_v1(ref.token) == OS_MODULE_OK);
    api = NULL;
    assert(os_module_stop_v1(module.id) == OS_MODULE_OK);
    assert(!os_module_active_v1(module.id));
}

static void replace(Proposal p, uint32_t status) {
    Head old = api->head();
    assert(old.generation == gen && old.status == OS_ACCOUNTS_OK);
    assert(api->replace(p) == status);
    Head h = api->head();
    if (status != OS_ACCOUNTS_OK) {
        assert(memcmp(&old,&h,sizeof h)==0);
        verify(&live); // Check all live rows, not just the unchanged generation.
        ++rejected;
        return;
    }
    assert(h.generation > gen && h.status == OS_ACCOUNTS_OK && !h.reserved);
    assert(h.accounts == p.rows.accounts && h.groups == p.rows.groups);
    gen = h.generation;
    live = p;
    ++accepted;
}

static void query(Query q, Entry want) {
    Entry got = api->lookup(q);
    assert(memcmp(&got,&want,sizeof got)==0);
    ++lookups;
    stale += want.status == OS_ACCOUNTS_STALE;
}

static void verify(const Proposal *p) {
    const struct os_accounts_rows_v1 *r = &p->rows;
    for (unsigned k=OS_ACCOUNT_ENTRY;k<=OS_GROUP_ENTRY;++k) {
        bool user = k == OS_ACCOUNT_ENTRY;
        for (unsigned i=0;i<(user ? r->accounts : r->groups);++i) {
            uint32_t id = user ? r->users[i].uid : r->group[i].gid;
            Name n = user ? r->users[i].name : r->group[i].name;
            Entry e = {.generation=gen,.kind=k,.id=id,.name=n,
                       .primary_gid=user ? r->users[i].primary_gid : 0};
            query((Query){.generation=gen,.kind=k,.id=id}, e);
            query((Query){.generation=gen,.kind=k,.name=n}, e);
        }
    }
}

static bool lower(unsigned c) { return c>='a' && c<='z'; }
static bool digit(unsigned c) { return c>='0' && c<='9'; }

static bool label(const uint8_t *s, size_t n) {
    if (!n || n>=24 || !lower(s[0])) return false;
    for (size_t i=1;i<n;++i)
        if (!lower(s[i]) && !digit(s[i]) && s[i]!='-' && s[i]!='_') return false;
    return true;
}

static void component(const uint8_t *s, size_t n) {
    static const uint8_t leaf[]="d.0";
    bool home = label(s,n) && !(n==4 && !memcmp(s,"root",4));
    assert(components(s,n,leaf,3) == (home ? 7u : 0u));
    if (n>24) return; // The fixed ABI field cannot represent longer inputs.
    Name f = {0};
    memcpy(f.bytes,s,n);
    size_t end=0;
    while (end<24 && f.bytes[end]) ++end;
    bool metadata = label(f.bytes,end);
    for (size_t i=end;i<24;++i) metadata &= (f.bytes[i]==0);
    Proposal p={.version=1,.size=sizeof p,.rows={.accounts=1,.groups=1}};
    p.rows.users[0].uid=1001;
    p.rows.users[0].primary_gid=p.rows.group[0].gid=1000;
    for (unsigned side=0;side<2;++side) {
        p.expected_generation=gen;
        p.rows.users[0].name=side ? (Name){"sample"} : f;
        p.rows.group[0].name=side ? f : (Name){"sample"};
        replace(p, metadata ? OS_ACCOUNTS_OK : OS_ACCOUNTS_INVALID);
        if (metadata) verify(&p);
    }
}

static void boundaries(void) {
    static const uint8_t a[]="sample";
    static const char *const edges[]={"","root","root-","root_","root0","a.b","/","..","a/","9","a-b"};
    for (size_t i=0;i<sizeof edges/sizeof *edges;++i)
        component((const uint8_t *)edges[i],strlen(edges[i]));
    uint8_t field[33];
    unsigned names=0, leaves=0;
    for (size_t n=1;n<=32;++n) {
        memset(field,'a',n);
        for (size_t pos=0;pos<n;++pos) {
            for (unsigned c=0;c<256;++c) {
                field[pos]=(uint8_t)c;
                if (n<=25) {
                    component(field,n);
                    ++names;
                }
                bool ok=n<=31 && (lower(c) || (c>='A' && c<='Z') || digit(c) ||
                                 (pos && (c=='-' || c=='_' || c=='.')));
                assert(components(a,6,field,n)==(ok ? 7u : 1u));
                ++leaves;
            }
            field[pos]='a';
        }
    }
    assert(components(a,6,field,0)==1u);
    printf("name_substitutions=%u named_edges=%zu leaf_substitutions=%u empty_leaf=1\n",
           names,sizeof edges/sizeof *edges,leaves);
}

static const uint32_t ids[8]={1,999,1000,1001,65535,65536,2147483648u,UINT32_MAX-1};
static const Name tags[8]={{"a"},{"v-1"},{"v_2"},{"x0"},{"x1"},{"x2"},{"x3"},{"x1234567890123456789012"}};
static unsigned permutations;

static void matrix(Proposal *p, unsigned depth, unsigned used) {
    if (depth<8) {
        for (unsigned k=0;k<8;++k) if (!(used&(1u<<k))) {
            p->rows.users[depth].uid=ids[k];
            p->rows.users[depth].primary_gid=ids[(k+3)%8];
            matrix(p,depth+1,used|(1u<<k));
        }
        return;
    }
    p->expected_generation=gen;
    replace(*p,OS_ACCOUNTS_OK);
    verify(p);
    query((Query){.generation=p->expected_generation,.kind=OS_ACCOUNT_ENTRY,.name=tags[0]},
          (Entry){.status=OS_ACCOUNTS_STALE});
    ++permutations;
}

static void mapping(void) {
    Proposal p={.version=1,.size=sizeof p,.rows={.accounts=8,.groups=8}};
    for (unsigned i=0;i<8;++i) {
        p.rows.users[i].name=tags[i];
        p.rows.group[7-i].name=tags[i];
        p.rows.group[7-i].gid=ids[i];
    }
    matrix(&p,0,0);
    assert(permutations==40320);
    for (unsigned k=0;k<8;++k) {
        for (unsigned i=0;i<8;++i) p.rows.users[i].primary_gid=ids[k];
        p.expected_generation=gen;
        replace(p,OS_ACCOUNTS_OK);
        verify(&p);
    }
    replace(p,OS_ACCOUNTS_STALE);
    p.expected_generation=gen;
    const unsigned prior=rejected;
#define REJECT(member,value,why) do { Proposal bad=p; bad.member=(value); \
        replace(bad,OS_ACCOUNTS_##why); } while (0)
    REJECT(version,2,VERSION);
    REJECT(size,sizeof p-1,INVALID);
    REJECT(rows.accounts,9,LIMIT);
    REJECT(rows.groups,9,LIMIT);
    REJECT(rows.accounts,7,INVALID);
    REJECT(rows.groups,7,INVALID);
    REJECT(rows.group[7].reserved,1,INVALID);
    REJECT(rows.group[7].name,p.rows.group[0].name,DUPLICATE);
    REJECT(rows.users[7].name,p.rows.users[0].name,DUPLICATE);
    REJECT(rows.group[7].gid,p.rows.group[0].gid,DUPLICATE);
    REJECT(rows.users[7].uid,p.rows.users[0].uid,DUPLICATE);
    REJECT(rows.users[7].primary_gid,4444,NO_GROUP);
    REJECT(rows.group[0].gid,4444,NO_GROUP);
    for (unsigned i=0;i<2;++i) {
        uint32_t invalid=i ? UINT32_MAX : 0;
        REJECT(rows.group[7].gid,invalid,INVALID);
        REJECT(rows.users[7].uid,invalid,INVALID);
        REJECT(rows.users[7].primary_gid,invalid,INVALID);
    }
#undef REJECT
    printf("permutations=%u shared_primary_groups=8 atomic_refusals=%u\n",permutations,rejected-prior);
    // Both names and numbers belong to the queried namespace and generation.
    for (unsigned k=OS_ACCOUNT_ENTRY;k<=OS_GROUP_ENTRY;++k) {
        query((Query){.generation=gen,.kind=k},(Entry){.status=OS_ACCOUNTS_INVALID});
        query((Query){.generation=gen,.kind=k,.id=UINT32_MAX},(Entry){.status=OS_ACCOUNTS_INVALID});
        query((Query){.generation=gen,.kind=k,.name={"v/1"}},(Entry){.status=OS_ACCOUNTS_INVALID});
        query((Query){.generation=gen,.kind=k,.name={"v\0x"}},(Entry){.status=OS_ACCOUNTS_INVALID});
        query((Query){.generation=gen,.kind=k,.id=4444},(Entry){.status=OS_ACCOUNTS_NOT_FOUND});
        query((Query){.generation=gen,.kind=k,.name={"absent"}},(Entry){.status=OS_ACCOUNTS_NOT_FOUND});
    }
    for (unsigned i=0;i<64;++i) {
        uint64_t old=gen;
        stop();
        assert(os_module_start_v1(module.id)==OS_MODULE_OK);
        acquire();
        replace(p,OS_ACCOUNTS_STALE);
        for (unsigned k=OS_ACCOUNT_ENTRY;k<=OS_GROUP_ENTRY;++k) {
            query((Query){.generation=old,.kind=k,.id=ids[0]},(Entry){.status=OS_ACCOUNTS_STALE});
            query((Query){.generation=gen,.kind=k,.id=ids[0]},(Entry){.status=OS_ACCOUNTS_NOT_FOUND});
        }
        p.expected_generation=gen;
        replace(p,OS_ACCOUNTS_OK);
        verify(&p);
        query((Query){.generation=old,.kind=OS_ACCOUNT_ENTRY,.name=tags[0]},(Entry){.status=OS_ACCOUNTS_STALE});
        query((Query){.generation=gen,.kind=OS_ACCOUNT_ENTRY,.id=ids[0],.name=tags[0]},
              (Entry){.status=OS_ACCOUNTS_INVALID});
        p.expected_generation=gen;
    }
}

int main(void) {
    assert(os_modules_boot_v1(&module,1,NULL,NULL)==OS_MODULE_OK);
    acquire();
    boundaries();
    mapping();
    stop();
    printf("rebuilds=64 replacements=%u rejected=%u lookups=%u stale_lookups=%u PASS\n",
           accepted,rejected,lookups,stale);
    return 0;
}
