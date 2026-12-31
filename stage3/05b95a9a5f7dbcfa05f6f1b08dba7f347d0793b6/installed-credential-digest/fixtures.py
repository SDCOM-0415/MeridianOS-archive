"""Synthetic positive fixtures only: no files, no supplied credentials or deployment pins."""
import hashlib, os, secrets, struct, sys
for layout in (1, 2):
    secret = secrets.token_hex(16).encode("ascii")
    ids = bytes([1])*16 + bytes([2])*16
    ids += bytes([3])*16 + bytes([4])*16 if layout == 2 else bytes(32)
    name = b'guest_demo'.ljust(24, b'\0')
    seed = struct.pack('<4sBBBBQIIQ', b'MFAC', 1, layout, 1, 0, 151, 1000, 1000, 0o700) + ids + name
    prefix = struct.pack('<4sBBBBIBB2xQQQII', b'MLPV', 1, 1, 1, layout, 600000, 16, 32,
                         151, 7, 9, 1000, 1000) + name + ids + os.urandom(16)
    assert len(seed) == 120 and len(prefix) == 152
    record = seed + prefix + hashlib.pbkdf2_hmac('sha256', secret, prefix, 600000, dklen=32)
    slot = struct.pack('<QQQQ', 1, 2, 3, 0 if layout == 1 else 4) + ids + record
    assert len(slot) == 400
    sys.stdout.buffer.write(secret + hashlib.sha256(record).digest() + slot)
