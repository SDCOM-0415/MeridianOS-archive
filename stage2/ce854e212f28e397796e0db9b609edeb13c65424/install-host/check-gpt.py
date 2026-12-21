import struct, zlib, pathlib
head=pathlib.Path('gpt-head.bin').read_bytes()
tail=pathlib.Path('gpt-tail.bin').read_bytes()
assert head[1024:]==tail[:-512]
for header, current, other, table in [(head[512:1024],1,131071,2),(tail[-512:],131071,1,131039)]:
    assert header[0:8] == b'EFI PART'
    assert struct.unpack_from('<I',header,12)[0] == 92
    assert struct.unpack_from('<I',header,16)[0] == zlib.crc32(header[:16]+bytes(4)+header[20:92])
    assert struct.unpack_from('<QQQQ',header,24)==(current,other,2048,131038)
    assert struct.unpack_from('<QIII',header,72)==(table,128,128,zlib.crc32(head[1024:]))
assert struct.unpack_from('<QQ',head,1024+32)==(2048,129023)
assert head[1024:1040].hex()=='28732ac11ff8d211ba4b00a0c93ec93b'
print('Protective MBR + primary and backup GPT headers, entry array, ESP type and CRCs PASS')
