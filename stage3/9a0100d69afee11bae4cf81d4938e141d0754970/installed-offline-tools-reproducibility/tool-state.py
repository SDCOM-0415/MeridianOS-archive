from pathlib import Path
from sys import argv
from hashlib import sha256
d=Path('build/installed-root')
prefix=str(Path.cwd().resolve()).encode()+b'/src/'
remap=b'/MeridianOS/src/'
tool=argv[1]
kind=argv[2]
names=['libmeridian_installed_root.rlib','mrd-installed-root']
if kind=='both': names+=['libmeridian_elf.rlib','mrd-installed-programs']
for name in names:
 b=(d/name).read_bytes()
 assert (prefix in b)==(tool=='off'),name
 assert (remap in b)==(tool=='on'),name
 print(tool,name,len(b),sha256(b).hexdigest())
