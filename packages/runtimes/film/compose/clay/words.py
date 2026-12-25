"""Any words as a mask for form.py: words.py <text> <out folder>. It writes logo8k.png there and copies what form.py reads."""

import os
import pathlib
import shutil
import sys

import cv2
import numpy as np
from PIL import Image, ImageDraw, ImageFont

here = pathlib.Path(os.path.dirname(os.path.abspath(__file__)))
text, out = sys.argv[1], pathlib.Path(sys.argv[2])
out.mkdir(parents=True, exist_ok=True)
font = ImageFont.truetype(str(here / "../../fonts/sg.ttf"), 800)
font.set_variation_by_axes([700 if a["name"] in (b"Weight", "Weight") else a["default"] for a in font.get_variation_axes()])
rng = np.random.default_rng(4)
page, x = Image.new("L", (12000, 1600)), 200.0
for c in text:                               # every letter is cut on its own, so none stands quite like the next
    one = Image.new("L", (1200, 1600))
    ImageDraw.Draw(one).text((200, 300), c, font=font, fill=255)
    page.paste(255, (int(x) - 200, 0), one.rotate(rng.uniform(-1.8, 1.8), Image.BICUBIC, center=(400, 1000)))
    x += font.getlength(c) + 14
a = cv2.GaussianBlur(np.asarray(page, np.float32) / 255, (0, 0), 9)
a = np.clip((a - 0.5) * 12 + 0.5, 0, 1)
ys, xs = np.where(a > 0.5)
a = a[ys.min():ys.max() + 1, xs.min():xs.max() + 1]
a = cv2.resize(a, None, fx=7340 / a.shape[1], fy=7340 / a.shape[1], interpolation=cv2.INTER_AREA)[:, :7340]
sheet = np.zeros((2400, 7940), np.uint8)
y = (2400 - a.shape[0]) // 2
sheet[y:y + a.shape[0], 300:300 + a.shape[1]] = a * 255
cv2.imwrite(str(out / "logo8k.png"), sheet)
for name in ("icon.py", "form.py", "mark4k.png"):
    shutil.copy(here / name, out / name)
