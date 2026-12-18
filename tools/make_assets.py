#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif (PIL, deterministic)."""
import math, os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACC = (244, 114, 182)
BG, PANEL, LINE, TXT, MUT = (11, 15, 23), (22, 32, 47), (38, 52, 76), (232, 237, 245), (159, 176, 199)
TITLE = 'Texture and Mouthfeel Lab'
SUB = 'Crisp, creamy, chewy — design the bite layer by layer.'
STATS = [('Contrast score', 60), ('Total', 29), ('Dominant', 'crisp'), ('Balance', 'lively')]
MOTIF = 'layers'
N = 1983

def font(size, bold=False):
    name = "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"
    for base in ("/usr/share/fonts/truetype/dejavu/", "/usr/share/fonts/"):
        p = base + name
        if os.path.exists(p):
            return ImageFont.truetype(p, size)
    return ImageFont.load_default()

def motif(d, cx, cy, s, phase=0.0):
    if MOTIF == "vineyard":
        for r in range(4):
            y = cy + (-78 + r * 48) * s
            d.line([cx - 190*s, y + 34*s, cx + 190*s, y - 22*s], fill=LINE, width=max(2, int(4*s)))
            for c in range(6):
                x = cx + (-150 + c * 60) * s
                yy = y + (24 - c * 9) * s + 3 * s * math.sin(phase + c)
                for dx, dy in ((0,0),(-11,12),(11,12),(0,23)):
                    d.ellipse([x+(dx-10)*s, yy+(dy-10)*s, x+(dx+10)*s, yy+(dy+10)*s], fill=ACC)
                d.ellipse([x, yy-22*s, x+24*s, yy-8*s], fill=(74,222,128))
    elif MOTIF == "crystals":
        d.ellipse([cx-130*s, cy-110*s, cx+130*s, cy+110*s], outline=LINE, width=max(2,int(4*s)))
        d.ellipse([cx-92*s, cy-78*s, cx+92*s, cy+78*s], outline=LINE, width=max(2,int(3*s)))
        pts = [(0,-58,38),(-62,-16,26),(62,-16,26),(-98,34,19),(-32,28,22),(32,28,22),(98,34,19),(0,66,24),(-66,72,15),(66,72,15)]
        for x, y, r in pts:
            yy = y + 4*math.sin(phase + x/40)
            d.polygon([(cx+x*s, cy+(yy-r)*s), (cx+(x+r*0.72)*s, cy+yy*s), (cx+x*s, cy+(yy+r)*s), (cx+(x-r*0.72)*s, cy+yy*s)], fill=ACC)
            d.polygon([(cx+x*s, cy+(yy-r)*s), (cx+(x+r*0.72)*s, cy+yy*s), (cx+x*s, cy+yy*s)], fill=(224,242,254))
    elif MOTIF == "waves":
        cols = [ACC, (34,211,238), (163,230,53), (250,204,21)]
        for i, col in enumerate(cols):
            y = cy + (-84 + i * 38) * s
            pts = [(cx + x*s, y + 16*s*math.sin((x/46) + phase + i)) for x in range(-200, 201, 8)]
            d.line(pts, fill=col, width=max(2, int(7*s)))
        for dx in (-120, 0, 120):
            d.pieslice([cx+(dx-56)*s, cy+52*s, cx+(dx+56)*s, cy+140*s], 0, 180, fill=PANEL, outline=ACC, width=max(2,int(4*s)))
            d.ellipse([cx+(dx-40)*s, cy+86*s, cx+(dx+40)*s, cy+104*s], fill=ACC)
    elif MOTIF == "layers":
        cols = [ACC, (251,146,60), (250,204,21), (74,222,128), (56,189,248)]
        hs = [42, 58, 32, 50, 38]; y = cy - 112*s
        for i, (col, h) in enumerate(zip(cols, hs)):
            wob = 5*s*math.sin(phase + i*1.3)
            d.rounded_rectangle([cx-170*s+wob, y, cx+170*s+wob, y+h*s], radius=int(14*s), fill=col)
            y += (h + 6) * s
    else:  # table
        d.rounded_rectangle([cx-200*s, cy-118*s, cx+200*s, cy+118*s], radius=int(20*s), fill=(20,16,33), outline=(59,47,94), width=max(2,int(4*s)))
        d.ellipse([cx-86*s, cy-86*s, cx+38*s, cy+38*s], fill=(30,24,54), outline=ACC, width=max(2,int(5*s)))
        d.ellipse([cx-58*s, cy-58*s, cx+10*s, cy+10*s], outline=ACC, width=max(2,int(3*s)))
        for dx, dy, col in ((-42,-38,(244,114,182)),(-6,-46,(74,222,128)),(-24,-6,(250,204,21)),(2,-14,(251,146,60)),(-50,-2,(56,189,248))):
            d.ellipse([cx+(dx-14)*s, cy+(dy-14)*s, cx+(dx+14)*s, cy+(dy+14)*s], fill=col)
        d.ellipse([cx+78*s, cy-92*s, cx+142*s, cy-28*s], fill=(30,24,54), outline=ACC, width=max(2,int(4*s)))
        d.ellipse([cx+88*s, cy+34*s, cx+134*s, cy+80*s], fill=(30,24,54), outline=(250,204,21), width=max(2,int(4*s)))
        d.rounded_rectangle([cx-168*s, cy-84*s, cx-158*s, cy+84*s], radius=int(5*s), fill=MUT)
        d.rounded_rectangle([cx+150*s, cy-10*s, cx+160*s, cy+84*s], radius=int(5*s), fill=MUT)

def frame(w, h, phase, reveal):
    img = Image.new("RGB", (w, h), BG)
    d = ImageDraw.Draw(img)
    d.ellipse([w*0.62, -h*0.55, w*1.25, h*0.35], fill=tuple(int(c*0.22) for c in ACC))
    d.text((48, 40), "ara" + str(N), font=font(30, True), fill=ACC)
    d.text((48, 82), TITLE, font=font(44, True), fill=TXT)
    d.text((50, 140), SUB, font=font(23), fill=MUT)
    for i, lang in enumerate(("EN", "PT", "ES")):
        x = w - 250 + i * 74
        d.rounded_rectangle([x, 42, x+62, 84], radius=21, fill=ACC if i == 0 else PANEL, outline=LINE)
        d.text((x+16, 52), lang, font=font(21, True), fill=(11,15,23) if i == 0 else MUT)
    motif(d, w//2, int(h*0.52), w/1200.0, phase)
    shown = max(1, int(round(len(STATS) * reveal)))
    cw = (w - 96 - 18*(len(STATS)-1)) // len(STATS)
    for i, (label, value) in enumerate(STATS[:shown]):
        x = 48 + i * (cw + 18); y = h - 150
        d.rounded_rectangle([x, y, x+cw, y+104], radius=18, fill=PANEL, outline=LINE, width=2)
        d.text((x+20, y+16), str(value), font=font(38, True), fill=ACC)
        d.text((x+20, y+66), label, font=font(19), fill=MUT)
    return img

def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(1200, 675, 0.6, 1.0).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(800, 450, i*0.55, (i+1)/10) for i in range(10)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=140, loop=0)
    print("assets/print.png assets/demo.gif")

if __name__ == "__main__":
    main()
