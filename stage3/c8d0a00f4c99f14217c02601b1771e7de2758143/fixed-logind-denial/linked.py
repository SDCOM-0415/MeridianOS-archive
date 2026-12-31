"""Use actual unsealed deployment PE, map and its COFF entry; direct refs, never boot."""
from pathlib import Path
from subprocess import check_output
from hashlib import sha256
import re, struct
base=Path("build/installed-root")
mapped=(base/"kernel.map").read_text().splitlines()
pe=(base/"kernel.base").read_bytes()
addresses={x[1]:int(x[2],16) for line in mapped if len(x:=line.split())>=4 and x[0].startswith("0001:") and re.fullmatch(r"[0-9a-fA-F]{16}",x[2])}
print("PE template SHA256",sha256(pe).hexdigest())
print("main.obj SHA256",sha256((base/"boot/main.obj").read_bytes()).hexdigest())
reloc=check_output(["objdump","-r",base/"boot/main.obj"],text=True)
print("main.obj direct call relocations")
for line in reloc.splitlines():
    if "REL32" in line and re.search(r'\bos_(process_(boot_(terminal|authority|credentials)|installed_init|login_source)|console_(vault|source|capture)|installed_verifier_(poll|record))_v1\b',line):
        print(line)
disasm=check_output(["objdump","-dw",base/"kernel.base"],text=True)
calls={}
for line in disasm.splitlines():
    m=re.search(r'^\s*([0-9a-f]+):.*\b(?:call|jmp)\s+0x([0-9a-f]+)\s*$',line)
    if m: calls.setdefault(int(m[2],16),[]).append(m[1])
def verify(name,count):
    match=[x for x in addresses if x==name or (name.startswith('_ZN') and x.startswith(name+'17h'))]
    assert len(match)==1,match
    address=addresses[match[0]]
    direct=calls.get(address,[])
    packed=pe.count(struct.pack('<Q',address))
    print(f"{name} address={address:x} call/jmp={len(direct)} from={','.join(direct) or '-'} absolute64={packed}")
    assert len(direct)==count,(name,direct,count)
    if count==0:assert packed==0,name
for n,count in [('process_boot_terminal',1),('process_boot_authority',1),
                ('process_installed_init',1),('installed_verifier_poll',2),
                ('process_login_source',0),('console_source',0),('console_vault',0),
                ('process_boot_credentials',1),('console_begin',0),
                ('console_capture',0),('console_submit',0)]:
    verify('os_'+n+'_v1',count)
for n in ['8register','6review','10custody_v111verifier_v17reserve',
          '10custody_v111verifier_v16submit','10custody_v111verifier_v14take']:
    verify('_ZN11login_owner'+n,0)
print("PASS: direct references in this exact template only. Not an indirect-call proof or a guest result.")
