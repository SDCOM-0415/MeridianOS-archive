"""Check both GPT copies/CRCs, MBR geometry, DATA FAT geometry, and boot isolation."""
import struct, zlib, pathlib

for size in (64, 128):
    count = size * 2048
    head = pathlib.Path(f'gpt-{size}-head.bin').read_bytes()
    tail = pathlib.Path(f'gpt-{size}-tail.bin').read_bytes()
    assert head[1024:] == tail[:-512]
    entries = head[1024:]
    assert struct.unpack_from('<II', head, 454) == (1, count - 1)
    for header, current, other, table in [(head[512:1024],1,count-1,2),(tail[-512:],count-1,1,count-33)]:
        assert header[:8] == b'EFI PART'
        assert struct.unpack_from('<I',header,12)[0] == 92
        assert struct.unpack_from('<I',header,16)[0] == zlib.crc32(header[:16]+bytes(4)+header[20:92])
        assert struct.unpack_from('<QQQQ',header,24)==(current,other,2048,count-34)
        assert struct.unpack_from('<QIII',header,72)==(table,128,128,zlib.crc32(entries))
    assert struct.unpack_from('<QQ',entries,32)==(2048,129023)
    assert entries[:16].hex()=='28732ac11ff8d211ba4b00a0c93ec93b'
    mbr = pathlib.Path(f'mbr-{size}.bin').read_bytes()
    assert mbr[446] == 0x80 and mbr[450] == 0x0c
    assert struct.unpack_from('<II',mbr,454)==(2048,126976)
    if size == 128:
        assert entries[128:144].hex()=='a2a0d0ebe5b9334487c068b6b72699c7'
        assert entries[16:32] != entries[144:160]
        assert struct.unpack_from('<QQ',entries,160)==(133120,260095)
        assert not any(entries[256:])
        assert mbr[462]==0 and mbr[466]==0x0c
        assert struct.unpack_from('<II',mbr,470)==(133120,126976)
        assert not any(mbr[478:510])
    else:
        assert not any(entries[128:]) and not any(mbr[462:510])
    print(f'{size} MiB: MBR and opposite-mode exclusion + both GPT layouts, checksums and partition bounds PASS')

for variant in ('legacy', 'uefi'):
    with open(f'{variant}-data.fat', 'rb') as disk:
        assert len(disk.read(512))==512
        disk.seek(0)
        bpb = disk.read(512)
        assert bpb[67:71] == b'MRDD' and bpb[-2:] == b'\x55\xaa'
        assert bpb[11:17]==b'\0\2\1\x20\0\2'
        assert struct.unpack_from('<IIIII',bpb,28)==(133120,126976,1024,0,2)
        info = disk.read(512)
        assert struct.unpack_from('<III',info,484) == (0x61417272,0xffffffff,0xffffffff)
        disk.seek(6*512)
        assert disk.read(512) == bpb and disk.read(512) == info
        disk.seek(32*512); a=disk.read(1024*512)
        assert a==disk.read(1024*512)
        assert struct.unpack_from('<III',a)==(0x0ffffff8,0x0fffffff,0x0fffffff) and not any(a[12:])
        assert not any(disk.read(512))
        print(f'{variant} FAT32 DATA: standard BPB, FSInfo, dual FATs and empty root PASS')
