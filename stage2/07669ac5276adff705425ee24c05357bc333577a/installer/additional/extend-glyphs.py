#!/usr/bin/env python3
"""Extend the existing OFL 1.1 Shell subset. Run from a MeridianOS checkout."""
from pathlib import Path
import hashlib
import re
import sys
from PIL import ImageFont, Image, ImageDraw

target = Path("src/kernel/shell_glyphs.h")
table = target.read_text()
header, sep, body = table.partition("    {\n        {0x")
assert sep
tail = body[body.rfind("\n    }"):]
embedded = {int(k, 16): v for v, k in re.findall(
    r"^(        \{0x([a-f0-9]{4}), \{[^}]+\}\}, /\* . \*/)$", table, re.M)}
assert len(embedded) == int(re.search(r"glyphs\[([0-9]+)\]", header)[1])
used = {ord(ch) for p in ("src/kernel/shell_help.h", "src/kernel/locale.c")
        for ch in Path(p).read_text() if ord(ch) > 127}
font_path = Path(sys.argv[1] if len(sys.argv) > 1 else "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc")
assert hashlib.sha256(font_path.read_bytes()).hexdigest() in header
font = ImageFont.truetype(font_path, 16, index=2)
missing = used - embedded.keys()
print("font:", font.getname(), "new glyphs:", len(missing))
for cp in sorted(missing):
    bitmap = Image.new("L", (16, 16))
    ImageDraw.Draw(bitmap).text((0, 14), chr(cp), fill=255, font=font, anchor="ls")
    rows = [sum((bitmap.getpixel((x, y)) >= 108) << (15 - x) for x in range(16)) for y in range(16)]
    assert any(rows)
    hexrows = ",".join(f"0x{r:04x}" for r in rows)
    embedded[cp] = "        {0x%04x, {%s}}, /* %s */" % (cp, hexrows, chr(cp))
new = re.sub(r"glyphs\[[0-9]+\]", f"glyphs[{len(embedded)}]", header)
new += "    {\n" + "\n".join(embedded[k] for k in sorted(embedded)) + tail
target.write_text(new)
print("total:", len(embedded))
