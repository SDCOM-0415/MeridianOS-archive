"""Run from a throwaway git archive at 0025c88 after make native-init native-mountd."""
from pathlib import Path
from hashlib import sha256
here = Path(__file__).resolve().parent
if Path(".git").exists() or not Path("src/kernel/main.c").is_file():
    raise SystemExit("Run only in a new, disposable git archive, not a checkout.")
blobs = []
for name, digest in [('init','c59d7578fdf6024cf86fc0d0ce33cd4ab22508be9ed6eb76d9ea8415b9de67f3'),
                     ('mountd','c9f30d1ef19f79209bde4645f41a47d1bfe76755b058b62fc23f23efaae8eaa9')]:
    data = Path(f'build/native-{name}/{name}').read_bytes()
    if sha256(data).hexdigest() != digest: raise SystemExit(f'Unexpected {name} ELF')
    chunks = [','.join(str(b) for b in data[i:i+32]) for i in range(0,len(data),32)]
    blobs.append(f'static const uint8_t {name}_blob[] = {{\n'+',\n'.join(chunks)+'\n};\n')
Path("src/kernel/mapqa-input.h").write_text(''.join(blobs))
Path("src/kernel/main.c").write_bytes((here / "mapqa.c").read_bytes())
Path("mapqa.mk").write_text('$(BUILD)/obj/src/kernel/user_space.rs.obj: private RUST_MODULE_FLAGS += -C opt-level=s\n')
