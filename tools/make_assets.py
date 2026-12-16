"""Gera assets/print.png e assets/demo.gif (PIL): sinapses luminosas no escuro."""
import math
import os
import random
from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
FUNDO, AZUL, OURO, CREME, CINZA = (5, 9, 20), (88, 140, 220), (255, 215, 106), (255, 243, 207), (147, 169, 201)
rng = random.Random(955)
NOS = [(rng.uniform(70, 1130), rng.uniform(150, 640), rng.uniform(3, 7)) for _ in range(64)]
ARESTAS = []
for i, (x, y, _) in enumerate(NOS):
    perto = sorted(((math.hypot(x - a, y - b), j) for j, (a, b, _) in enumerate(NOS) if j != i))[:2]
    ARESTAS += [(i, j) for _, j in perto]


def fonte(tam, negrito=False):
    for caminho in ("/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf" if negrito
                    else "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
                    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"):
        if os.path.exists(caminho):
            return ImageFont.truetype(caminho, tam)
    return ImageFont.load_default()


def cena(fase=0.0):
    W, H = 1200, 760
    img = Image.new("RGB", (W, H), FUNDO)
    d = ImageDraw.Draw(img, "RGBA")
    for cx, cy, r in ((600, 400, 330), (600, 400, 230), (600, 400, 140)):
        d.ellipse([cx - r, cy - r * 0.72, cx + r, cy + r * 0.72], fill=(16, 34, 66, 46))
    for i, j in ARESTAS:
        d.line([NOS[i][:2], NOS[j][:2]], fill=AZUL + (70,), width=1)
    # pulsos viajando pelas arestas
    for k, (i, j) in enumerate(ARESTAS[::3]):
        p = (fase + k * 0.173) % 1.0
        x = NOS[i][0] + (NOS[j][0] - NOS[i][0]) * p
        y = NOS[i][1] + (NOS[j][1] - NOS[i][1]) * p
        d.ellipse([x - 11, y - 11, x + 11, y + 11], fill=OURO + (52,))
        d.ellipse([x - 4, y - 4, x + 4, y + 4], fill=(255, 238, 170, 255))
    for idx, (x, y, r) in enumerate(NOS):
        brilho = 0.65 + 0.35 * math.sin(fase * 6.28 + idx)
        d.ellipse([x - r * 2.6, y - r * 2.6, x + r * 2.6, y + r * 2.6],
                  fill=OURO + (int(38 * brilho),))
        d.ellipse([x - r, y - r, x + r, y + r], fill=OURO + (255,))
    d.text((64, 46), "ARA 955 — CHIPS NEUROMÓRFICOS", font=fonte(33, True), fill=CREME)
    d.text((64, 90), "64 neurônios integra-e-dispara · spikes luminosos · energia só no disparo",
           font=fonte(19), fill=CINZA)
    d.text((64, H - 50), "SIMULAÇÃO ROTULADA — energia por spike inventada · 127.0.0.1:9550",
           font=fonte(17), fill=(91, 113, 148))
    return img


def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    cena(0.35).save(os.path.join(RAIZ, "assets", "print.png"))
    quadros = [cena(i / 10) for i in range(10)]
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=300, loop=0)
    print("assets gerados: print.png, demo.gif")


if __name__ == "__main__":
    main()
