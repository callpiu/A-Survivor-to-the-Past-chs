"""Run from the project root with the 12px zh_hans Fusion Pixel TTF."""
import sys,json,re,hashlib
from pathlib import Path
from PIL import Image,ImageFont,ImageDraw,ImageFilter
from fontTools.ttLib import TTFont
p=Path("data/lang")
def read(lang):
    raw=(p/(lang+'.ron')).read_text(encoding='utf8')
    entries=re.findall(r'^\s*("[^"]+"): (".*"),\s*$',raw,re.M)
    d={json.loads(k):json.loads(v) for k,v in entries}
    assert len(d)==len(entries)==2644
    return d
en,zh=map(read,['en','zh'])
assert list(en)==list(zh)
def tokens(s):
    return sorted(re.findall(r'\{[^}]+\}|\*|\n|▶',s))
for k,s in zh.items():
    assert bool(s)==bool(en[k]) and tokens(s)==tokens(en[k]),(k,s,en[k])
    if k.startswith('changelog.'):
        assert [l[:2] for l in s.splitlines()]==[l[:2] for l in en[k].splitlines()], k
src=sys.argv[1]
font=ImageFont.truetype(src,12)
cm=TTFont(src).getBestCmap()
def glyphs(strings):
    return ''.join(sorted({c for c in ''.join(strings) if ord(c)>=128 and c not in '▶'}))
tracks=json.loads((p/'zh.tracks.ron').read_text(encoding='utf8'))
assert len(tracks)==49
network=json.loads((p/'zh.net.ron').read_text(encoding='utf8'))
# Selector arrows are missing from the original menu font.
main='<>'+glyphs([*network.values(), *zh.values(), *tracks.values(), '海拉鲁幸存者'])
ink=glyphs([zh['ui.poster_title'],zh['ui.captured']])
missing=[c for c in main if ord(c) not in cm]
assert not missing,missing
chars=main+ink
w=4096
cols=w//13
out=Image.new("RGBA",(w,(len(chars)+cols-1)//cols*13))
assert out.height<=4096  # Packed into unused atlas cells by zh_font.rs
for i,c in enumerate(chars):
    cell=Image.new('L',(13,13))
    ImageDraw.Draw(cell).text((1,0),c,font=font,fill=255)
    assert cell.getbbox(),c
    pos=(i%cols*13,i//cols*13)
    if i<len(main):
        out.paste((0,0,112,255),pos,cell.filter(ImageFilter.MaxFilter(3)))
    out.paste((248,248,248,255),pos,cell)
out.save(p/'zh.png')
(p/'zh.glyphs').write_text(main+'\n'+ink+'\n',encoding='utf8',newline='\n')
print(json.dumps(dict(keys=len(zh),empty=sum(not s for s in zh.values()),missing=missing,main=len(main),ink=len(ink),size=out.size,controls="PASS",font_sha256=hashlib.sha256(Path(src).read_bytes()).hexdigest())))
