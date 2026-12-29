"""Small, nonbootable ext4 metadata fixtures. No users, files or device I/O."""
import struct

def crc(seed, data):
    for x in data:
        seed ^= x
        for _ in range(8):
            seed = (seed >> 1) ^ (0x82f63b78 if seed & 1 else 0)
    return seed

def pack(buf, pos, fmt, *values):
    struct.pack_into("<"+fmt, buf, pos, *values)

def build(root):
    # Only allocated blocks exist in this mock partition reader.
    pages = [bytearray(4096) for _ in range(263 if root else 261)]
    sb = memoryview(pages[0])[1024:2048]
    uuid = bytes([2 if root else 4])*16
    seed = crc(0xffffffff, uuid)
    used_inodes = 12 if root else 10
    free_b, free_i = 16384-len(pages), 4096-used_inodes
    pack(sb, 0, "5I", 4096, 16384, 0, free_b, free_i)
    pack(sb, 24, "5I", 2, 2, 32768, 32768, 4096)
    pack(sb, 56, "HH", 0xef53, 1)
    pack(sb, 76, "I", 1)
    pack(sb, 84, "IH", 11, 256)
    pack(sb, 96, "II16s", 0xc2, 0x440, uuid)
    pack(sb, 254, "H", 64)
    pack(sb, 348, "HH", 32, 32)
    sb[373] = 1
    pack(sb, 1020, "I", crc(0xffffffff, sb[:1020]))
    gd = memoryview(pages[1])[:64]
    pack(gd, 0, "IIIHHHH", 2, 3, 4, free_b, free_i, 3 if root else 1, 4)
    for ix, size, bits, used in [(2,4096,16384,len(pages)),(3,512,4096,used_inodes)]:
        for j in list(range(used))+list(range(bits,32768)):
            pages[ix][j//8] |= 1 << (j%8)
        chk = crc(seed, pages[ix][:size])
        pack(gd, 24+2*(ix-2), "H", chk & 65535)
        pack(gd, 56+2*(ix-2), "H", chk >> 16)
    pack(gd, 28, "H", free_i)
    pack(gd, 30, "H", crc(crc(seed,bytes(4)), gd) & 65535)
    def directory(num, block, mode, children):
        node = memoryview(pages[4])[(num-1)*256:num*256]
        pack(node, 0, "H", 0x4000|mode)
        pack(node, 4, "I", 4096)
        pack(node, 26, "HII", 2+len(children), 8, 0x80000)
        pack(node, 40, "HHH", 0xf30a, 1, 4)
        pack(node, 52, "IHHI", 0, 1, 0, block)
        pack(node, 128, "H", 32)
        base = crc(seed,struct.pack("<II",num,0))
        check = crc(base,node)
        pack(node, 124, "H", check & 65535)
        pack(node, 130, "H", check >> 16)
        entries = [(num,b"."),(2,b"..")]+children
        pos=0
        d=pages[block]
        for i,(ino,name) in enumerate(entries):
            size = 4084-pos if i+1==len(entries) else 12
            pack(d, pos, "IHBB", ino, size, len(name), 2)
            d[pos+8:pos+8+len(name)] = name
            pos += size
        pack(d,4084,"IHBBI",0,12,0,0xde,crc(base,d[:4084]))
    directory(2,260,0o755,[(11,b"home"),(12,b"root")] if root else [])
    if root:
        directory(11,261,0o755,[])
        directory(12,262,0o700,[])
    with open("root.blocks" if root else "home.blocks","xb") as out:
        out.writelines(pages)

build(True)
build(False)
