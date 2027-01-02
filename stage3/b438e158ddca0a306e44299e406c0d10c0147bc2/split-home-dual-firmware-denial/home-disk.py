from pathlib import Path
import os,struct,zlib,uuid
n=135168
partfirst,partlength=2048,131072
u=lambda s: uuid.UUID(s).bytes_le
mbr=bytearray(512);mbr[446:462]=struct.pack('<B3sB3sII',0,bytes([0,2,0]),0xee,b'\xff'*3,1,n-1);mbr[510:]=b'\x55\xaa'
table=bytearray(16384)
struct.pack_into('<16s16sQQQ',table,0,u('0fc63daf-8483-4772-8e79-3d69d8477de4'),u('f7dc61ac-8cfd-44ee-abb9-dc4893fd1c91'),partfirst,partfirst+partlength-1,0)
def hdr(at,peer,rows):
 buf=bytearray(512)
 struct.pack_into('<8sIIIIQQQQ16sQIII',buf,0,b'EFI PART',65536,92,0,0,at,peer,34,n-34,u('d3147f44-d244-4a32-a346-1b945ed50461'),rows,128,128,zlib.crc32(table))
 struct.pack_into('<I',buf,16,zlib.crc32(buf[:92]))
 return buf
payload=Path(os.environ['CHECKED_HOME_EXT4']).read_bytes()
assert len(payload)==partlength*512 and partfirst+partlength< n-33
with Path('home.img').open('xb') as f:
 f.truncate(n*512);f.write(mbr);f.write(hdr(1,n-1,2));f.write(table)
 f.seek(partfirst*512);f.write(payload)
 f.seek((n-33)*512);f.write(table);f.write(hdr(n-1,1,n-33))
assert Path('home.img').stat().st_size==66<<20
with Path('home.img').open('rb') as f:
 f.seek(34*512);assert f.read(512)==bytes(512)
