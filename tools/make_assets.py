#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif do ARA 119 (PIL, determinístico).

Cena: preto com aquarela lateral (rosa/âmbar/azul), anéis neon e a
escala tipográfica; no GIF a razão cresce e os degraus abrem.
"""
import os

from PIL import Image, ImageDraw, ImageFilter, ImageFont

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ASSETS = os.path.join(RAIZ, "assets")
W, H = 820, 460
B = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"
R = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"


def f(caminho, tam):
    return ImageFont.truetype(caminho, tam)


def aquarela(img):
    camada = Image.new("RGB", (W, H), (0, 0, 0))
    d = ImageDraw.Draw(camada)
    d.ellipse([-150, -60, 130, 220], fill=(150, 30, 90))
    d.ellipse([-160, 140, 120, 400], fill=(150, 95, 10))
    d.ellipse([-150, 300, 140, 560], fill=(15, 90, 140))
    camada = camada.filter(ImageFilter.GaussianBlur(45))
    return Image.blend(img, Image.blend(img, camada, 0.85), 0.75)


def cena(razao):
    img = Image.new("RGB", (W, H), (5, 5, 5))
    img = aquarela(img)
    d = ImageDraw.Draw(img, "RGBA")
    for i, rotulo in enumerate(["Tipografia", "Cor", "Espaçamento"]):
        x = 110 + i * 150
        cor = (236, 72, 153) if i == 0 else (255, 255, 255, 26)
        d.rounded_rectangle([x, 24, x + 138, 54], radius=15, fill=cor)
        d.text((x + 69, 39), rotulo, font=f(R, 13), fill=(250, 245, 255), anchor="mm")
    d.text((110, 68), "Design Essencial", font=f(B, 32), fill=(250, 245, 255))
    d.text((110, 108), f"ARA 119 · base 16px × razão {razao:.2f}",
           font=f(R, 14), fill=(216, 180, 254))
    for i, cor in enumerate([(236, 72, 153), (245, 158, 11), (56, 189, 248)]):
        cx = 640 + i * 62
        d.ellipse([cx - 26, 66, cx + 26, 118], outline=cor, width=6)
    degraus = [("capa", 5), ("manchete", 4), ("título", 3),
               ("subtítulo", 2), ("destaque", 1), ("corpo", 0), ("legenda", -1)]
    y = 146
    for nome, n in degraus:
        px = 16 * razao ** n
        tam = max(11, min(44, int(px)))
        d.text((110, y), "Design", font=f(B, tam), fill=(250, 245, 255))
        d.text((760, y + tam // 2), f"{nome} · {px:.1f}px", font=f(R, 13),
               fill=(240, 171, 252), anchor="rm")
        y += tam + 13
    tons = [(46, 16, 101), (76, 29, 149), (109, 40, 217),
            (139, 92, 246), (167, 139, 250), (221, 214, 254)]
    for i, tom in enumerate(tons):
        x = 110 + i * 112
        d.rounded_rectangle([x, 414, x + 100, 444], radius=10, fill=tom)
    return img


def main():
    os.makedirs(ASSETS, exist_ok=True)
    cena(1.25).save(os.path.join(ASSETS, "print.png"))
    quadros = [cena(r) for r in (1.13, 1.13, 1.2, 1.25, 1.33, 1.42, 1.42, 1.25)]
    quadros[0].save(os.path.join(ASSETS, "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=430, loop=0)
    print("assets do ara119 gerados")


if __name__ == "__main__":
    main()
