"""Read-only host GPT scanner comparison. The in-memory reader has no filesystem."""
from pathlib import Path
import ctypes as C, os, platform, random, statistics, struct, time, uuid, zlib
T=Path(__file__).resolve().parent
U32=C.c_uint32
P=C.c_void_p
READ=C.CFUNCTYPE(P,U32,U32,U32)
def bind(tag):
    scan=C.CDLL(str(T/(tag+'.so'))).os_partuuid_scan_v1
    scan.argtypes=[C.POINTER(U32),U32,READ,C.c_char_p,U32,P]
    scan.restype=U32
    crc=C.CDLL(str(T/(tag+'-probe.so'))).crc_probe
    crc.argtypes=[C.c_char_p,C.c_size_t,U32]
    crc.restype=U32
    return scan,crc
CASES=[bind(t) for t in ['base','src']]
def vectors():
    rng=random.Random(20261229)
    known=[(b'',0),(b'123456789',0xcbf43926),(b'abc',0x352441c2),(bytes(range(256)),0x29058c73)]
    for data,ref in known:
        assert zlib.crc32(data)==ref
        for _,probe in CASES: assert probe(data,len(data),0)==ref
    checks=0
    # Exercise every low-byte index, plus split updates with nonzero initial CRC.
    for seed in [0,1,0xffffffff,0xfedcba98]:
        for i in range(256):
            data=bytes([i])
            for _,probe in CASES: assert probe(data,1,seed)==zlib.crc32(data,seed)
            checks+=1
    for size in [0,1,2,3,7,8,15,16,31,32,63,64,91,92,93,127,128,129,511,512,513,4095,4096,4097,16383,16384,16385,32768]:
        data=rng.randbytes(size)
        seed=rng.getrandbits(32)
        want=zlib.crc32(data,seed)
        for cut in sorted({0,min(1,size),size//2,max(0,size-1),size}):
            for _,probe in CASES:
                prev=probe(data,cut,seed)
                assert probe(data[cut:],size-cut,prev)==want
            checks+=1
    print('crc: known=4 seeded-single+split=%s matched Python zlib on both'%checks,flush=True)
DISK=uuid.UUID('aed6b766-7cf4-4c04-ae84-afeeea7c2001')
KIND=uuid.UUID('0fc63daf-8483-4772-8e79-3d69d8477de4')
ROOT=uuid.UUID('36fa641f-7aa1-40f0-b39d-815fcda28e29')
HOME=uuid.UUID('50222e9c-7b32-43dd-8061-488f3c10d205')
KEY=str(ROOT).encode()
OK,INVALID,MISSING,CONFLICT,BAD,INCOMPLETE=range(6)
def fixture(vols,bad=''):
    n=2048+vols*131072+2048
    last=n-1
    mbr=bytearray(512)
    struct.pack_into('<B3sB3sII',mbr,446,0,b'\x00\x02\x00',0xee,b'\xff'*3,1,last)
    mbr[510:]=b'\x55\xaa'
    table=bytearray(128*128)
    for i in range(vols):
        first=2048+131072*i
        if i and bad=='overlap': first-=1
        id=ROOT if not i or bad=='duplicate' else HOME
        struct.pack_into('<16s16sQQQ',table,128*i,KIND.bytes_le,id.bytes_le,first,first+131071,0)
    def header(backup):
        h=bytearray(512)
        struct.pack_into('<8sIIIIQQQQ16sQIII',h,0,b'EFI PART',0x10000,92,0,0,last if backup else 1,
                        1 if backup else last,34,last-33,DISK.bytes_le,last-32 if backup else 2,128,128,zlib.crc32(table))
        struct.pack_into('<I',h,16,zlib.crc32(h[:92]))
        return h
    order=[(0,0,1),(0,1,1),(0,last,1),(0,2,32),(0,last-32,32)]
    parts=[mbr,header(False),header(True),table,table.copy()]
    if bad=='primary-header': parts[1][16]^=1
    if bad=='backup-header': parts[2][16]^=1
    if bad=='mbr': mbr[510]=0
    if bad=='primary-table': parts[3][16383]^=1
    if bad=='backup-table': parts[4][16383]^=1
    if bad=='same-invalid-crc': parts[3][16383]^=1;parts[4][16383]^=1
    return n,order,[bytes(p) for p in parts]
def reader(artifact,fail=-1,trace=None):
    n,order,parts=artifact
    blocks={k:C.create_string_buffer(v) for k,v in zip(order,parts)}
    def read(disk,sector,size):
        k=(disk,sector,size)
        if trace is not None:
            trace.append(k)
            if len(trace)==fail: return None
        return C.addressof(blocks[k]) if k in blocks else None
    return READ(read)
def run(scan,artifact,key,fail):
    n,order,parts=artifact
    trace=[]
    callback=reader(artifact,fail,trace)
    out=(C.c_uint64*122)()
    C.memset(out,0xa5,976)
    code=scan(C.byref(U32(n)),1,callback,key,len(key or b''),out)
    return code,trace,bytes(out)
def matrix():
    total=negative=0
    for vols in (1,2):
        valid=fixture(vols)
        cases=[('full',valid,None,-1,OK,5),('key',valid,KEY,-1,OK,5),('key2',valid,KEY.upper(),-1,OK,5),
               ('missing',valid,str(KIND).encode(),-1,MISSING,5),('invalid',valid,b'?',-1,INVALID,0)]
        cases.extend(('short-'+str(i),valid,None,i,INCOMPLETE,i) for i in range(1,6))
        for bad,nread in [('mbr',1),('primary-header',3),('backup-header',3),('primary-table',5),('backup-table',5),('same-invalid-crc',5)]:
            cases.append((bad,fixture(vols,bad),KEY,-1,BAD,nread))
        if vols==2:
            cases.extend([(name,fixture(2,name),KEY,-1,code,5) for name,code in [('overlap',BAD),('duplicate',CONFLICT)]])
        for name,artifact,key,fail,want,nread in cases:
            r1,r2=[run(scan,artifact,key,fail) for scan,_ in CASES]
            assert r1==r2,(vols,name,r1[0],r2[0])
            code,trace,out=r1
            assert code==want and trace==artifact[1][:nread],(vols,name,code,trace)
            if want==OK:
                assert struct.unpack_from('<III',out)==(vols,1 if key else vols,1)
                assert out[16:32]==DISK.bytes
                assert struct.unpack_from('<QQII',out,80)==(2048,131072,1,1)
                assert out[104:120]==ROOT.bytes and out[120:136]==KIND.bytes
                if vols==2 and key is None: assert out[160:176]==HOME.bytes
            else:
                assert out==bytes(976)
                negative+=1
            total+=1
    print('paired scan cases=%s accepted=%s rejected=%s report[976] and read traces identical'%(total,total-negative,negative),flush=True)
def bench(vols,bad,want):
    spec=fixture(vols,bad)
    cb=reader(spec)
    capacity=C.byref(U32(spec[0]))
    out=(C.c_uint64*122)()
    def batch(i,count):
        scan=CASES[i][0]
        t=time.process_time_ns()
        for j in range(count):
            rc=scan(capacity,1,cb,KEY if j%3==0 else None,36 if j%3==0 else 0,out)
            if rc!=want: raise RuntimeError(rc)
        return (time.process_time_ns()-t)/count
    for i in (0,1): batch(i,48)
    measurements=[[],[]]
    for round in range(12):
        for i in ((0,1) if round%2==0 else (1,0)):
            measurements[i].append(batch(i,160))
    a,b=map(statistics.median,measurements)
    print('vols=%d fixture=%s 12x160 scans ns/scan CPU median base=%.0f table=%.0f ratio=%.3fx'%(vols,bad or 'valid',a,b,a/b))
    for i,run in enumerate(measurements):
        print(('base','table')[i],','.join(str(round_ns) for round_ns in map(int,run)))
    print('faster pairs:',sum(y<x for x,y in zip(*measurements)),flush=True)
if __name__=='__main__':
    if not __debug__: raise SystemExit('Do not disable assertions')
    print(platform.machine(),platform.python_version(),'clock=process_time_ns, synthetic metadata in RAM, no device wait or guest')
    vectors()
    matrix()
    bench(1,'',OK)
    bench(2,'',OK)
    bench(2,'same-invalid-crc',BAD)
