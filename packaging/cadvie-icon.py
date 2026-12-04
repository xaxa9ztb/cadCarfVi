#!/usr/bin/env python3
"""Draw the CADVie app icon and write every PNG/ICNS file in assets/app-icon/.

The icon is drawn here from shapes, so this script is its source: a red tile with a faint drafting
grid, a white "V" drawn as two connected line segments, and yellow grip squares on its three points, as
a selected line shows in a CAD program. Own work of the CADVie contributors, MIT OR Apache-2.0.

    python3 packaging/cadvie-icon.py          # needs Pillow
    cargo xtask ico assets/app-icon/cadcraft.ico <the ico-*.png it prints>

File names are kept (cadcraft-*.png, ai.storyteller.cadcraft.png) so the build and packaging
scripts that embed them need no change.
"""
import os
import sys
import tempfile

from PIL import Image, ImageDraw

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DIR = os.path.join(ROOT, "assets", "app-icon")
APP_ID = "ai.storyteller.cadcraft"
SS = 4  # supersampling factor for smooth edges

STABLE = {"top": (226, 52, 44), "bottom": (176, 22, 28)}
NIGHTLY = {"top": (140, 26, 24), "bottom": (96, 12, 16)}
WHITE = (255, 255, 255, 255)
YELLOW = (255, 205, 0, 255)
RIM = (120, 14, 18, 255)


def master(colors, size=1024):
    """The full-bleed 1024 px master: rounded tile, grid, V, snap square."""
    n = size * SS
    s = n / 1024.0  # design units are 1024 px

    # Vertical gradient background clipped to a rounded square.
    grad = Image.new("RGBA", (1, n))
    for y in range(n):
        t = y / (n - 1)
        c = tuple(round(a + (b - a) * t) for a, b in zip(colors["top"], colors["bottom"]))
        grad.putpixel((0, y), c + (255,))
    grad = grad.resize((n, n))
    mask = Image.new("L", (n, n), 0)
    ImageDraw.Draw(mask).rounded_rectangle([0, 0, n - 1, n - 1], radius=round(228 * s), fill=255)
    img = Image.new("RGBA", (n, n), (0, 0, 0, 0))
    img.paste(grad, (0, 0), mask)

    # Faint drafting grid, clipped to the tile.
    grid = Image.new("RGBA", (n, n), (0, 0, 0, 0))
    g = ImageDraw.Draw(grid)
    for i in range(1, 8):
        p = round(i * 128 * s)
        g.line([(p, 0), (p, n)], fill=(255, 255, 255, 34), width=round(6 * s))
        g.line([(0, p), (n, p)], fill=(255, 255, 255, 34), width=round(6 * s))
    clipped = Image.new("RGBA", (n, n), (0, 0, 0, 0))
    clipped.paste(grid, (0, 0), mask)
    img = Image.alpha_composite(img, clipped)

    d = ImageDraw.Draw(img)
    left, right, vertex = (236, 268), (788, 268), (512, 790)

    def pt(p):
        return (p[0] * s, p[1] * s)

    # The V: one polyline of two segments, as a drawn line looks once it is selected.
    d.line([pt(left), pt(vertex), pt(right)], fill=WHITE, width=round(84 * s), joint="curve")

    # Grip squares on the three points, filled, with a thin dark rim so they read on white and red.
    h = 62
    for c in (left, right, vertex):
        box = [(c[0] - h) * s, (c[1] - h) * s, (c[0] + h) * s, (c[1] + h) * s]
        d.rectangle(box, fill=YELLOW, outline=RIM, width=round(14 * s))

    return img.resize((size, size), Image.LANCZOS)


def scaled(img, size):
    return img.resize((size, size), Image.LANCZOS)


def macos(img):
    """Apple's grid: the 1024 tile sits in an 824 px square, so 418 px of 512 (47 px margin)."""
    out = Image.new("RGBA", (512, 512), (0, 0, 0, 0))
    out.paste(scaled(img, 418), (47, 47))
    return out


def main():
    stable = master(STABLE)
    nightly = master(NIGHTLY)

    stable.save(os.path.join(DIR, "cadcraft-1024.png"))
    for sz in (16, 24, 32, 48, 64, 128, 256, 512):
        sub = os.path.join(DIR, "hicolor", f"{sz}x{sz}", "apps")
        os.makedirs(sub, exist_ok=True)
        scaled(stable, sz).save(os.path.join(sub, APP_ID + ".png"))
    scaled(stable, 64).save(os.path.join(DIR, "cadcraft-64.png"))
    scaled(stable, 256).save(os.path.join(DIR, "cadcraft-256.png"))
    mac = macos(stable)
    mac.save(os.path.join(DIR, "cadcraft-macos-512.png"))
    big = Image.new("RGBA", (1024, 1024), (0, 0, 0, 0))
    big.paste(scaled(stable, 836), (94, 94))
    big.save(os.path.join(DIR, "cadcraft.icns"))

    nightly.save(os.path.join(DIR, "cadcraft-nightly-1024.png"))
    scaled(nightly, 256).save(os.path.join(DIR, "cadcraft-nightly.png"))
    nbig = Image.new("RGBA", (1024, 1024), (0, 0, 0, 0))
    nbig.paste(scaled(nightly, 836), (94, 94))
    nbig.save(os.path.join(DIR, "cadcraft-nightly.icns"))

    tmp = tempfile.mkdtemp(prefix="cadvie-ico-")
    for name, img in (("stable", stable), ("nightly", nightly)):
        paths = []
        for sz in (16, 20, 24, 32, 40, 48, 64, 128, 256):
            p = os.path.join(tmp, f"{name}-ico-{sz}.png")
            scaled(img, sz).save(p)
            paths.append(p)
        print(name, " ".join(paths))
    return 0


if __name__ == "__main__":
    sys.exit(main())
