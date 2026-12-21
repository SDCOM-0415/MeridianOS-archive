"""Compare two PE32+ images, allowing only COFF timestamp/debug differences."""
from pathlib import Path
import struct
import sys

files = [Path(x).read_bytes() for x in sys.argv[1:]]
assert len(files) == 2 and len(files[0]) == len(files[1])
mismatches = {i for i, (a, b) in enumerate(zip(*files)) if a != b}
print(f"Both size={len(files[0])}; differing bytes={len(mismatches)}")
for b in files:
    pe = struct.unpack_from("<I", b, 60)[0]
    opt = pe+24
    count, = struct.unpack_from("<H", b, pe+6)
    opt_size, = struct.unpack_from("<H", b, pe+20)
    table = opt+opt_size
    sections = [struct.unpack_from("<8sIIII", b, table+40*i) for i in range(count)]
    assert b[pe:pe+4] == b"PE\0\0" and struct.unpack_from("<H", b, opt)[0] == 0x20b
    rva, length = struct.unpack_from("<II", b, opt+112+6*8)
    debug = next(rva-va+off for _, _, va, raw_len, off in sections if 0 <= rva-va < raw_len)
    covered = set(range(pe+8, pe+12)) | set(range(debug, debug+length))
    for pos in range(debug, debug+length, 28):
        kind, size, _, start = struct.unpack_from("<IIII", b, pos+12)
        assert kind == 2 and b[start:start+4] == b"RSDS"
        covered.update(range(start, start+size))
    outside = sorted(mismatches - covered)
    print(f"Differences outside COFF timestamp and debug records: {outside}")
    assert not outside
