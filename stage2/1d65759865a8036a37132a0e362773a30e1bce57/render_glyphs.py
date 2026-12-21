# Regenerate only when the Shell language resources change. Not part of the guest build.
from PIL import Image, ImageFont, ImageDraw
from pathlib import Path
import hashlib, json
fontpath = Path('/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc')
assert hashlib.sha256(fontpath.read_bytes()).hexdigest()=='b76b0433203017ca80401b2ee0dd69350349871c4b19d504c34dbdd80541690a'
fonts = [ImageFont.truetype(str(fontpath),16,index=i) for i in [2,3]]
chars=sorted({ch for ch in (Path('src/kernel/locale.c').read_text() + Path('src/kernel/ramfs.rs').read_text() + Path('src/kernel/fat32.rs').read_text()) if ord(ch) >=128})
terms=Path('/usr/share/doc/fonts-noto-cjk/copyright').read_text().split('License: SIL-1.1\n')[-1].split('License: GPL-3+')[0]
terms='\n'.join('' if l==' .' else l[1:] for l in terms.splitlines()).strip()
assert terms.startswith('--') and 'SIL OPEN FONT LICENSE' in terms and terms.endswith('SOFTWARE.')
license='Meridian Shell Bitmap subset, derived from Noto Sans CJK Regular 2.004.\n© 2014-2021 Adobe (http://www.adobe.com/).\n'+terms+'\n'
out='''/* SPDX-License-Identifier: OFL-1.1
 * Meridian Shell Bitmap — modified, monochrome 16x16 subset only.
 * Upstream: https://github.com/notofonts/noto-cjk/tree/Sans2.004/Sans
 * NotoSansCJK-Regular.ttc SHA-256:
 * b76b0433203017ca80401b2ee0dd69350349871c4b19d504c34dbdd80541690a
 * SC face; TC fallback for Traditional Chinese. The OFL applies to the
 * font data, not to the renderer. Keep the license with the glyphs in the
 * linked image, not only in a source comment.
 */
struct shell_glyph { uint16_t code, rows[16]; };
static const struct {
    char license[%d];
    struct shell_glyph glyphs[%d];
} shell_font = {
'''%(1+len(license.encode()),len(chars))
out+='\n'.join('    '+json.dumps(l,ensure_ascii=False) for l in license.splitlines(keepends=True))+',\n    {\n'
for char in chars:
    font = fonts[1] if char in '體臺顯啟開關儲網檔統機電還碟試終斷設後過當餘時輸測隱傳變歷認顯鐘語埠壓標與選帶備類從棄為長寫驗誤導檢歸繁體發' else fonts[0]
    im = Image.new('L',(16,16))
    ImageDraw.Draw(im).text((0,14),char,255,font=font,anchor='ls')
    rows=[sum(int(im.getpixel((x,y))>=108)<<(15-x) for x in range(16)) for y in range(16)]
    assert any(rows), char
    out+= '        {0x%04x, {'%ord(char)+','.join('0x%04x'%r for r in rows)+'}}, /* '+char+' */\n'
out+='    }\n};\n'
Path('src/kernel/shell_glyphs.h').write_text(out)
print(len(chars),'CJK glyphs,',len(out.encode()),'bytes of font source')
