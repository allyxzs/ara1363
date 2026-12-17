#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic)."""
import math, os
from PIL import Image, ImageDraw, ImageFont
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = "#f5c542"; ACCENT2 = "#e8871e"; BG = (23, 17, 6)
def font(size, bold=False):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    return ImageFont.truetype(p, size) if os.path.exists(p) else ImageFont.load_default()
def hx(c): return tuple(int(c[i:i+2], 16) for i in (1, 3, 5))
def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), BG); d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        k = y / H
        d.line([(0, y), (W, y)], fill=tuple(int(BG[i] + (26 - BG[i]) * k) for i in range(3)))
    d.ellipse([-190, -230, 430, 330], fill=hx(ACCENT) + (52,))
    d.ellipse([810, 420, 1370, 910], fill=hx(ACCENT2) + (42,))
    d.rounded_rectangle([48, 34, 620, 92], 28, fill=(255,255,255,18), outline=(255,255,255,48))
    d.text((72, 49), "ARA 1363 · Regional Cuisine Explorer", font=font(25, True), fill=(242,246,255))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i * 72
        d.rounded_rectangle([x, 34, x+60, 92], 28, fill=hx(ACCENT) if i == 0 else (255,255,255,22))
        d.text((x+16, 50), lab, font=font(20, True), fill=(18,12,2) if i == 0 else (225,235,250))
    d.text((52, 116), "Ingredient map · dish connections", font=font(31, True), fill=(244,248,255))
    d.rounded_rectangle([48, 176, 716, 696], 32, fill=(255,255,255,15), outline=(255,255,255,52), width=2)
    pts = [(150, 620), (300, 470), (430, 540), (560, 380), (650, 500), (250, 300), (520, 240)]
    for i in range(len(pts) - 1):
        d.line([pts[i], pts[i+1]], fill=hx(ACCENT) + (150,), width=4)
    d.line([pts[0], pts[3]], fill=hx(ACCENT2) + (130,), width=3)
    d.line([pts[1], pts[5]], fill=hx(ACCENT2) + (130,), width=3)
    for i, (x, y) in enumerate(pts):
        r = 30 + int(6 * math.sin(t * 6 + i))
        d.ellipse([x-r, y-r, x+r, y+r], fill=hx(ACCENT) if i % 2 == 0 else hx(ACCENT2), outline=(255,255,255), width=3)
        d.text((x-16, y-14), str([62,59,47,45,42,42,39][i]), font=font(24, True), fill=(40,26,2))
    for i, lab in enumerate(["Tacacá", "Cuxá", "Churrasco", "Acarajé"]):
        d.text((pts[i][0]-42, pts[i][1]+42), lab, font=font(20, True), fill=(255,244,214))

    cards = [('DISHES FOUND', '7'), ('CONNECTIONS', '9'), ('CLOSEST', 'Tacacá 62')]
    for i, (lab, val) in enumerate(cards):
        y = 176 + i * 138
        d.rounded_rectangle([742, y, 1152, y+118], 28, fill=(255,255,255,18), outline=(255,255,255,48))
        d.text((772, y+18), lab, font=font(18, True), fill=hx(ACCENT))
        d.text((772, y+50), val, font=font(37, True), fill=(255,255,255))
        bw = int(320 * (0.35 + 0.6 * ((i + 1) / len(cards))) * (0.82 + 0.18 * t))
        d.rounded_rectangle([772, y+98, 772+bw, y+108], 5, fill=hx(ACCENT2))
    return img
def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.35).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i / 11) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=140, loop=0)
    print("assets ok")
if __name__ == "__main__":
    main()
