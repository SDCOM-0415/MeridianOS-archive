"""Build original/changed GPT scanner for host and UEFI, outside both trees."""
from pathlib import Path
import hashlib, subprocess as sp, sys
T=Path(__file__).resolve().parent
def sha(p): return hashlib.sha256(p.read_bytes()).hexdigest()
if len(sys.argv)!=3: raise SystemExit("build.py BASE_SRC CANDIDATE_SRC")
roots=[Path(p).resolve() for p in sys.argv[1:]]
flags="--edition=2021 --crate-type=lib --emit=obj -D warnings -C panic=abort -C opt-level=2 -C no-vectorize-loops -C no-vectorize-slp".split()
file='src/kernel/partuuid.rs'
def call(args,root): sp.run(args, cwd=root, check=True)
def build():
    call(['rustc','-Vv'],T)
    for tag,root in zip(('base','src'), roots):
        print('source',tag,sha(root / file),flush=True)
        for mode,cfg in [('default',[]),('diag',['--cfg','os_gpt_copy_diag']),('broker',['--cfg','os_installed_broker'])]:
            obj = T / (tag+'-'+mode+'.obj')
            call(['rustc',*flags,'--target','x86_64-unknown-uefi','-C','no-redzone=yes',*cfg,file,'-o',obj],root)
            print('uefi',obj.name,sha(obj),flush=True)
        opts=[] if tag=='base' else ['--cfg','os_installed_broker']
        so=T / (tag+'.so')
        obj=T / (tag+'.o')
        call(['rustc',*flags,'-C','relocation-model=pic',*opts,file,'-o',obj],root)
        call(['cc','-shared','-Wl,-z,defs','-o',so,obj],T)
        # Separate host-only checksum probe. Production scanner measured above has no wrapper.
        probe=T / (tag+'-probe.rs')
        probe.write_bytes((root / file).read_bytes()+b"""
#[no_mangle]
pub unsafe extern "C" fn crc_probe(data: *const u8, n: usize, seed: u32) -> u32 {
    !crc32_extend(!seed,slice::from_raw_parts(data, n))
}
""")
        po=T / (tag+'-probe.o')
        call(['rustc',*flags,'-C','relocation-model=pic',*opts,probe,'-o',po],T)
        call(['cc','-shared','-Wl,-z,defs','-o',T / (tag+'-probe.so'),po],T)
    for mode in ['default','diag']:
        assert (T / ('base-'+mode+'.obj')).read_bytes()==(T / ('src-'+mode+'.obj')).read_bytes()
    print('UEFI default and diag unchanged byte-for-byte')
    call(['llvm-size', 'base-default.obj', 'src-broker.obj'],T)
    call(['llvm-objdump','-h','src-broker.obj'],T)
    call(['llvm-nm','-u','src-broker.obj'],T)
if __name__=='__main__': build()
