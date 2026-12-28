"""Compare two build directories. Read-only; accepts only explained PE/medium differences."""
from pathlib import Path
from hashlib import sha256
import struct
import subprocess
import sys


def u32(blob, offset):
    return struct.unpack_from("<I", blob, offset)[0]


def inspect(image):
    pe = u32(image, 60)
    assert image[pe:pe+4] == b"PE\0\0"
    count, optlen = struct.unpack_from("<H12xH", image, pe + 6)
    opt = pe + 24
    assert struct.unpack_from("<H", image, opt)[0] == 0x20b
    assert u32(image, opt + 108) > 6
    debug, size = struct.unpack_from("<II", image, opt + 112 + 8 * 6)
    assert size == 28
    sections = []
    for i in range(count):
        s = opt + optlen + 40*i
        name = image[s:s+8].rstrip(b"\0").decode("ascii")
        rva, raw, ptr = struct.unpack_from("<III", image, s + 12)
        assert ptr + raw <= len(image)
        sections.append((name, rva, raw, ptr, u32(image, s + 36)))

    def locate(rva, length):
        hits = [p + rva - base for _, base, n, p, _ in sections
                if base <= rva and rva + length <= base + n]
        assert len(hits) == 1
        return hits[0]

    d = locate(debug, size)
    kind, n, addr, filepos = struct.unpack_from("<IIII", image, d + 12)
    assert kind == 2 and n >= 25 and locate(addr, n) == filepos
    assert image[filepos:filepos+4] == b"RSDS"
    assert image[filepos+24:filepos+n].rstrip(b"\0") == b"kernel.pdb"
    executable = {name: sha256(image[p:p+n]).hexdigest()
                  for name, _, n, p, bits in sections if bits & 0x20000000}
    assert executable
    return filepos + 4, executable


def occurrences(blob, member, number):
    pos = -1
    hits = []
    while True:
        pos = blob.find(member, pos + 1)
        if pos < 0:
            break
        hits.append(pos)
    assert len(hits) == number
    return hits


def diff(a, b):
    assert len(a) == len(b)
    return {i for i, (x, y) in enumerate(zip(a, b)) if x != y}


def payload(a, b, label, child=None):
    start, codes = inspect(a)
    assert inspect(b) == (start, codes)
    observed = diff(a, b)
    ids = observed.intersection(range(start, start + 16))
    assert ids and len(ids) <= 8 and max(ids) < start + 8
    allowed = ids.copy()
    if child:
        x, y, changes = child
        pos, = occurrences(a, x, 1)
        assert occurrences(b, y, 1) == [pos]
        assert u32(a, pos - 4) == u32(b, pos - 4) == len(x)
        allowed.update(pos+i for i in changes)
        # payload.asm: three MBR+stage2 pairs after PE, then POSIX cksum.
        ck = pos + len(x) + 3 * (512 + 16384)
        for whole, part in ((a, x), (b, y)):
            checksum = int(subprocess.check_output(["cksum"], input=part).split()[0])
            assert u32(whole, ck) == checksum
        allowed.update(ck+i for i in diff(a[ck:ck+4], b[ck:ck+4]))
        print("embedded", pos, "cksum", ck)
    assert observed == allowed, sorted(observed - allowed)[:24]
    print(label, "size", len(a), "RSDS GUID offset", start, "GUID changed bytes", len(ids),
          "total changed bytes", len(observed), "executable sections", codes)
    return a, b, observed


def check(directory1, directory2):
    def pair(name):
        return tuple((d / name).read_bytes() for d in (directory1, directory2))

    efi = payload(*pair("esp/EFI/BOOT/BOOTX64.EFI"), "EFI")
    live = payload(*pair("live/BOOTX64.EFI"), "Live", efi)
    bios = pair("meridian-bios.img")
    for x, y in zip(bios, efi[:2]):
        assert occurrences(x, y, 1) == [33 * 512]
    assert diff(*bios) == {33*512+i for i in efi[2]}
    for file, n in (("MeridianOS-x86_64.iso", 3), ("MeridianOS-x86_64-usb.img", 2)):
        a, b = pair(file)
        hits = occurrences(a, live[0], n)
        assert occurrences(b, live[1], n) == hits
        expected = {pos+i for pos in hits for i in live[2]}
        if n == 3:
            pos, = occurrences(a, bios[0], 1)
            assert occurrences(b, bios[1], 1) == [pos]
            expected.update(pos+i for i in diff(*bios))
            image = (hits[0] // 2048 - 9) * 2048
            for iso in (a, b):
                assert u32(iso, image + 12) * 2048 == image
                length = u32(iso, image + 16)
                assert length >= hits[0]-image+len(live[0])
                checksum = sum(v[0] for v in struct.iter_unpack("<I", iso[image+64:image+length]))
                assert u32(iso, image + 20) == checksum & 0xffffffff
            expected.update(image+20+i for i in diff(a[image+20:image+24], b[image+20:image+24]))
        # Compare all other bytes, not just a representative sample.
        cursor = 0
        for i in sorted(expected):
            assert a[cursor:i] == b[cursor:i] and a[i] != b[i]
            cursor = i + 1
        assert a[cursor:] == b[cursor:]
        print(file, "Live copies", hits, "only explained changes", len(expected))
    print("PASS: exact executable sections and exhaustive byte attribution")


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) != 3:
        raise SystemExit("python3 verify-derived.py ORIGINAL_BUILD CANDIDATE_BUILD")
    check(*map(Path, sys.argv[1:]))
