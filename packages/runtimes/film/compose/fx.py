"""Light, glass and glow for the film. Pictures are float32 RGB, 0 to 1, in the order that they are seen."""
import cv2
import numpy as np
from PIL import Image, ImageDraw, ImageFont

RED = np.float32([1.0, 0.16, 0.10])
BLUE = np.float32([0.16, 0.36, 1.0])
HOT = np.float32([1.0, 0.62, 0.40])


def soft(t, a, b):
    """0 before a, 1 after b, and an easy way between."""
    u = min(1.0, max(0.0, (t - a) / (b - a)))
    return u * u * u * (u * (u * 6 - 15) + 10)


def step(x, a, b):
    u = np.clip((x - a) / (b - a), 0, 1)
    return u * u * (3 - 2 * u)


def wide(img, sigma, part=4):
    """A wide blur, worked out on a small copy."""
    h, w = img.shape[:2]
    small = cv2.resize(img, (max(2, w // part), max(2, h // part)), interpolation=cv2.INTER_AREA)
    return cv2.resize(cv2.GaussianBlur(small, (0, 0), max(0.4, sigma / part)), (w, h), interpolation=cv2.INTER_LINEAR)


def bloom(img, much=0.5, floor=0.55):
    """Bright light spreads near, far and very far."""
    k = img.shape[1] / 1920
    over = np.maximum(img - floor, 0) * 1.6
    return img + much * (0.55 * wide(over, 9 * k, 2) + 0.55 * wide(over, 34 * k, 6) + 0.6 * wide(over, 120 * k, 16))


def streak(img, much, tint=(0.35, 0.55, 1.0)):
    """The long flat flare of an anamorphic lens."""
    h, w = img.shape[:2]
    small = cv2.resize(np.maximum(img - 0.82, 0), (w // 8, h // 4), interpolation=cv2.INTER_AREA)
    line = cv2.blur(cv2.blur(small, (w // 40 | 1, 1)), (w // 28 | 1, 1))
    return img + cv2.resize(line, (w, h)) * np.float32(tint) * much


def far_of(aov):
    return aov[..., 1].astype(np.float32) * 0.512 + aov[..., 2].astype(np.float32) * 0.002


def lens_blur(img, far, focus, reach, radius):
    """Behind the people the picture goes out of focus. What is sharp does not bleed into it."""
    much = np.clip((far - focus) / reach, 0, 1)
    back = (much > 0.02).astype(np.float32)[..., None]
    k = img.shape[1] / 1920
    lift = img ** 2.2
    out = img
    for share, size in ((0.35, 0.4), (1.0, 1.0)):
        s = radius * size * k
        total = wide(back, s, 2)[..., None] if back.ndim == 3 else back
        soft_one = (wide(lift * back, s, 2) / np.maximum(total, 1e-3)) ** (1 / 2.2)
        mix = np.clip(much / share, 0, 1)[..., None] if share < 1 else np.clip((much - 0.35) / 0.65, 0, 1)[..., None]
        out = out * (1 - mix) + soft_one * mix
    return out


_NOISE = {}


def smoke(w, h, t, seed=3):
    """Slow smoke, 0 to 1."""
    if seed not in _NOISE:
        rng = np.random.default_rng(seed)
        tile = np.zeros((256, 512), np.float32)
        for size, share in ((4, 1.0), (8, 0.6), (16, 0.35), (32, 0.2)):
            grid = rng.random((size, size * 2), np.float32)
            grid = np.pad(grid, ((0, 1), (0, 1)), mode="wrap")
            tile += share * cv2.resize(grid, (512, 256), interpolation=cv2.INTER_CUBIC)
        _NOISE[seed] = (tile - tile.min()) / (tile.max() - tile.min())
    tile = _NOISE[seed]
    a = np.roll(tile, (int(t * 5), int(t * 17)), (0, 1))
    b = np.roll(tile[:, ::-1], (int(-t * 4), int(t * 9)), (0, 1))
    return cv2.resize(a * b * 1.7, (w, h), interpolation=cv2.INTER_CUBIC)


def motes(img, t, count, colour, seed=1, speed=0.02, size=2.2, bright=0.5, wind=(1, -0.15)):
    """Dust in the light: small round spots at three depths."""
    h, w = img.shape[:2]
    rng = np.random.default_rng(seed)
    at, deep = rng.random((count, 2)), rng.random(count) ** 2
    layer = np.zeros((h, w), np.float32)
    k = w / 1920
    for (x, y), d in zip(at, deep):
        go = speed * (0.4 + 2.2 * d)
        px = ((x + go * wind[0] * t + 0.004 * np.sin(t * 2 + x * 40)) % 1.0) * w
        py = ((y + go * wind[1] * t + 0.006 * np.sin(t * 1.3 + y * 50)) % 1.0) * h
        r = max(0.6, size * k * (0.35 + 2.4 * d))
        cv2.circle(layer, (int(px * 16), int(py * 16)), int(r * 16), float((1 - 0.72 * d) * (0.6 + 0.4 * np.sin(t * 3 + x * 90))), -1, cv2.LINE_AA, 4)
    layer = cv2.GaussianBlur(layer, (0, 0), 0.9 * k + 0.2)
    return img + layer[..., None] * np.float32(colour) * bright


def finish(img, t, w, h, grain=0.018):
    """Colour fringes at the edge of the lens, darker corners, and grain."""
    k = 1.0016
    def zoom(plane, by):
        return cv2.warpAffine(plane, np.float32([[by, 0, w / 2 * (1 - by)], [0, by, h / 2 * (1 - by)]]), (w, h), borderMode=cv2.BORDER_REPLICATE)
    img = np.dstack([zoom(img[..., 0], k), img[..., 1], zoom(img[..., 2], 1 / k)])
    if "vig" not in _NOISE or _NOISE["vig"].shape[:2] != (h, w):
        y, x = np.mgrid[-1:1:h * 1j, -1:1:w * 1j].astype(np.float32)
        _NOISE["vig"] = (1 - 0.34 * np.clip(x * x * 0.8 + y * y * 0.55, 0, 1.4) ** 1.4)[..., None]
        rng = np.random.default_rng(9)
        _NOISE["grain"] = cv2.GaussianBlur(rng.normal(0, 1, (h + 64, w + 64)).astype(np.float32), (0, 0), 0.7) * 1.8
    f = int(t * 24)
    a, b = (f * 37) % 64, (f * 23) % 64
    g = _NOISE["grain"][a:a + h, b:b + w][..., None]
    img = np.clip(img * _NOISE["vig"], 0, 4)
    # Bright light rolls off instead of being cut.
    img = np.where(img > 0.8, 0.8 + 0.2 * (1 - np.exp(-(img - 0.8) / 0.2)), img)
    return np.clip(img + g * grain * (0.4 + 0.6 * np.sqrt(np.clip(1 - img, 0, 1))), 0, 1)


class Eye:
    """A camera that looks at glass sheets. A sheet is 1 wide. From 1.2 away, straight on, it fills the picture."""

    def __init__(self, w, h, eye, at, roll=0.0):
        eye, at = np.float64(eye), np.float64(at)
        ahead = (at - eye) / np.linalg.norm(at - eye)
        right = np.cross(ahead, [0, 1, 0]); right /= np.linalg.norm(right)
        up = np.cross(right, ahead)
        c, s = np.cos(roll), np.sin(roll)
        self.right, self.up, self.ahead = right * c + up * s, up * c - right * s, ahead
        self.eye, self.w, self.h, self.f = eye, w, h, w * 1.2

    def see(self, p):
        p = np.float64(p) - self.eye
        z = p @ self.ahead
        return np.stack([self.w / 2 + self.f * (p @ self.right) / z, self.h / 2 - self.f * (p @ self.up) / z], -1), z


def put(canvas, img, alpha, eye, z, tall, flip=None, shade=1.0, gloss=0.0, solid=True):
    """Lays one sheet into the picture. `flip` is the height of the floor that mirrors it."""
    h, w = canvas.shape[:2]
    corners = np.float64([[-0.5, tall / 2, z], [0.5, tall / 2, z], [0.5, -tall / 2, z], [-0.5, -tall / 2, z]])
    if flip is not None:
        corners[:, 1] = 2 * flip - corners[:, 1]
    to, deep = eye.see(corners)
    if deep.min() < 0.03:
        return canvas, None
    ih, iw = img.shape[:2]
    across = np.linalg.norm(to[1] - to[0]) / iw
    if across < 0.62:
        by = 0.5 if across > 0.31 else 0.25
        img = cv2.resize(img, None, fx=by, fy=by, interpolation=cv2.INTER_AREA); ih, iw = img.shape[:2]
    m = cv2.getPerspectiveTransform(np.float32([[0, 0], [iw, 0], [iw, ih], [0, ih]]), np.float32(to))
    seen = cv2.warpPerspective(img, m, (w, h), flags=cv2.INTER_LINEAR)
    mask = np.zeros((h, w), np.uint8)
    cv2.fillConvexPoly(mask, np.int32(np.clip(to, -9e4, 9e4) * 16), 255, cv2.LINE_AA, 4)
    a = mask.astype(np.float32)[..., None] / 255 * alpha
    out = canvas * (1 - a) + seen * shade * a if solid else canvas + seen * shade * a
    if gloss:
        # A sheen that lies across the glass.
        x, y = np.meshgrid(np.linspace(0, 1, 160, dtype=np.float32), np.linspace(0, 1, 68, dtype=np.float32))
        sheen = np.exp(-(((x + y * 0.35 - gloss % 1.6 + 0.1) / 0.09) ** 2)) + 0.4 * np.exp(-(((x + y * 0.35 - gloss % 1.6 + 0.3) / 0.03) ** 2))
        m2 = cv2.getPerspectiveTransform(np.float32([[0, 0], [160, 0], [160, 68], [0, 68]]), np.float32(to))
        out = out + cv2.warpPerspective(sheen, m2, (w, h))[..., None] * 0.10 * a
    return out, to


def glow_line(layer, points, colour, width, closed=False):
    """Draws onto a layer that is glowed later."""
    points = np.int32(np.clip(points, -9e4, 9e4) * 16)
    cv2.polylines(layer, [points], closed, tuple(float(c) for c in colour), max(1, int(round(width))), cv2.LINE_AA, 4)


def neon(img, layer, much=1.0):
    k = img.shape[1] / 1920
    return img + layer * much + much * (0.9 * wide(layer, 5 * k, 2) + 1.0 * wide(layer, 20 * k, 4) + 1.1 * wide(layer, 70 * k, 12))


_TYPE = {}


def words(text, path, size, axes=None, gap=0):
    """Words as a mask, 0 to 1."""
    key = (text, path, size, tuple(axes or ()), gap)
    if key not in _TYPE:
        font = ImageFont.truetype(path, size)
        if axes:
            font.set_variation_by_axes(axes)
        wide_ = sum(font.getlength(c) + gap for c in text) if gap else font.getlength(text)
        pic = Image.new("L", (int(wide_) + size, int(size * 1.6)))
        d = ImageDraw.Draw(pic)
        if gap:
            x = size * 0.2
            for c in text:
                d.text((x, size * 0.15), c, font=font, fill=255); x += font.getlength(c) + gap
        else:
            d.text((size * 0.2, size * 0.15), text, font=font, fill=255)
        _TYPE[key] = np.asarray(pic, np.float32) / 255
    return _TYPE[key]


def lay(layer, mask, x, y, colour, much=1.0):
    """Adds a mask at a place. It may hang over the edge."""
    h, w = layer.shape[:2]
    mh, mw = mask.shape
    x, y = int(x), int(y)
    x0, y0, x1, y1 = max(0, x), max(0, y), min(w, x + mw), min(h, y + mh)
    if x1 > x0 and y1 > y0:
        layer[y0:y1, x0:x1] += mask[y0 - y:y1 - y, x0 - x:x1 - x, None] * np.float32(colour) * much
    return layer
