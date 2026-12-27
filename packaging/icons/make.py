"""Makes every icon size Windows asks for from public/icon-512.png.

    python3 packaging/icons/make.py      (needs Pillow; commit what it writes)

One 44 px picture used to serve the taskbar, Start and search, so Windows
stretched or shrank it and it looked blurry. The logo is only resized, never
redrawn. Taskbar and title bar sizes lose the see-through rim around the
square (16 of 512 px), which at 16 px is half a pixel of blur on every edge.
"""
import io
import struct
from pathlib import Path

from PIL import Image

here = Path(__file__).parent
logo = Image.open(here / "../../public/icon-512.png").convert("RGBA")
tight = logo.crop(logo.getchannel("A").point(lambda a: 255 if a > 127 else 0).getbbox())

assets = here / "msix"
assets.mkdir(exist_ok=True)
for old in assets.glob("*.png"):
    old.unlink()


def save(picture, size, name):
    picture.resize((size, size), Image.LANCZOS).save(assets / f"{name}.png", optimize=True)


# Tiles and the Store logo, for screens at 100% to 400%. None is larger than
# the 512 px original: Windows picks the nearest one there is.
for name, base in {"Square44x44Logo": 44, "Square71x71Logo": 71, "Square150x150Logo": 150, "StoreLogo": 50}.items():
    for scale in (100, 125, 150, 200, 400):
        size = int(base * scale / 100 + 0.5)
        if size <= logo.width:
            save(logo, size, f"{name}.scale-{scale}")

# Taskbar, Start list, search, Alt+Tab. "unplated": drawn as is, without a
# coloured square behind it, on a dark and on a light taskbar.
for size in (16, 20, 24, 30, 32, 36, 40, 48, 60, 64, 72, 80, 96, 256):
    for form in ("", "_altform-unplated", "_altform-lightunplated"):
        save(tight, size, f"Square44x44Logo.targetsize-{size}{form}")


def ico_entry(size):
    picture = tight.resize((size, size), Image.LANCZOS)
    if size == 256:
        out = io.BytesIO()
        picture.save(out, "PNG", optimize=True)
        return out.getvalue()
    pixels = picture.transpose(Image.FLIP_TOP_BOTTOM).tobytes("raw", "BGRA")
    mask = bytes((size + 31) // 32 * 4 * size)  # unused: the pixels carry alpha
    return struct.pack("<IiiHHIIiiII", 40, size, size * 2, 1, 32, 0, len(pixels) + len(mask), 0, 0, 0, 0) + pixels + mask


# The program's own icon: title bar and window, one picture per screen scale
# (src-tauri/src/lib.rs picks). 32 first: Tauri reads only the first.
sizes = (32, 16, 20, 24, 28, 36, 40, 48, 56, 64, 80, 96, 256)
entries = [ico_entry(s) for s in sizes]
head, at = struct.pack("<HHH", 0, 1, len(sizes)), 6 + 16 * len(sizes)
for s, data in zip(sizes, entries):
    head += struct.pack("<BBBBHHII", s % 256, s % 256, 0, 0, 1, 32, len(data), at)
    at += len(data)
(here / "icon.ico").write_bytes(head + b"".join(entries))
