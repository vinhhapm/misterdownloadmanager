"""Builds every app icon size from art/Vinh Download.png (art/Vinh Download.svg drawn at 1024 px).

- 48 px and up: the tile with the margin macOS's icon grid gives it.
- 16-32 px: the tile alone, edge to edge, so the V stays readable.

Writes crates/app/assets/icons/app/mdm-<size>.png, MDM.ico (all sizes) and the
browser extension's icons. Run from the repository root: python -I tools/icon/build_icon.py
"""

from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "art" / "Vinh Download.png"
APP = ROOT / "crates" / "app" / "assets" / "icons" / "app"
EXT = ROOT / "extension" / "icons"
SIZES = [16, 20, 24, 32, 48, 64, 128, 256]
# The tile alone, in source pixels (left, top, right, bottom).
TIGHT = (96, 96, 928, 928)


def square(im: Image.Image, box, pad: float) -> Image.Image:
    c = im.crop(box)
    w, h = c.size
    s = int(max(w, h) * (1 + 2 * pad))
    out = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    out.paste(c, ((s - w) // 2, (s - h) // 2), c)
    return out


def main() -> None:
    src = Image.open(SRC).convert("RGBA")
    full = square(src, (52, 52, 972, 972), 0.0)
    tight = square(src, TIGHT, 0.0)
    icons = {}
    for size in SIZES:
        base = tight if size <= 32 else full
        icons[size] = base.resize((size, size), Image.LANCZOS)
        icons[size].save(APP / f"mdm-{size}.png")
    big = icons[256]
    big.save(
        APP / "mdm.ico",
        sizes=[(s, s) for s in SIZES],
        append_images=[icons[s] for s in SIZES if s != 256],
    )
    for size in (16, 32, 48, 128):
        icons[size].save(EXT / f"icon-{size}.png")
    print("wrote", ", ".join(str(s) for s in SIZES), "+ mdm.ico + extension icons")


if __name__ == "__main__":
    main()
