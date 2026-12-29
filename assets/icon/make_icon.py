"""Uygulama simgesini crates/app/src/components/pixel.rs içindeki logodan üretir.

Çalıştırma: python3 assets/icon/make_icon.py  (Pillow gerekir)
"""
import re
from pathlib import Path
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[2]
SOURCE = (ROOT / "crates/app/src/components/pixel.rs").read_text()
LOGO = re.findall(r'^\s+"([.TMLS]{16})",$', SOURCE, re.M)[:16]
COLORS = {"T": "#c8a75d", "M": "#c8a75d", "L": "#2a9d7f", "S": "#ffffff"}
NAVY = "#0b1f3a"

# macOS simge ızgarası: 1024 tuvalde 824'lük, köşesi yuvarlak kare.
SIZE, BODY, RADIUS, PIXEL = 1024, 824, 185, 36
OVERSAMPLE = 4

big = Image.new("RGBA", (SIZE * OVERSAMPLE,) * 2, (0, 0, 0, 0))
edge = (SIZE - BODY) // 2
box = [edge * OVERSAMPLE, edge * OVERSAMPLE, (SIZE - edge) * OVERSAMPLE, (SIZE - edge) * OVERSAMPLE]
ImageDraw.Draw(big).rounded_rectangle(box, RADIUS * OVERSAMPLE, fill=NAVY)
icon = big.resize((SIZE, SIZE), Image.Resampling.LANCZOS)

draw = ImageDraw.Draw(icon)
start = (SIZE - PIXEL * 16) // 2
for y, row in enumerate(LOGO):
    for x, kind in enumerate(row):
        if kind in COLORS:
            left, top = start + x * PIXEL, start + y * PIXEL
            draw.rectangle([left, top, left + PIXEL - 1, top + PIXEL - 1], fill=COLORS[kind])

icon.save(ROOT / "assets/icon/icon.png")
icon.resize((512, 512), Image.Resampling.LANCZOS).save(ROOT / "assets/icon/icon-512.png")
icon.save(ROOT / "assets/icon/Algodit.icns")

# Tarayıcının araç çubuğunda 16 piksele iner: kenar boşluğu yok, logo büyük.
small = Image.new("RGBA", (128 * OVERSAMPLE,) * 2, (0, 0, 0, 0))
ImageDraw.Draw(small).rounded_rectangle([0, 0, *(128 * OVERSAMPLE - 1,) * 2], 20 * OVERSAMPLE, fill=NAVY)
small = small.resize((128, 128), Image.Resampling.LANCZOS)
logo = icon.crop((start, start, start + PIXEL * 16, start + PIXEL * 16)).resize((112, 112), Image.Resampling.NEAREST)
small.alpha_composite(logo, (8, 8))
small.save(ROOT / "extension/icon.png", optimize=True)
