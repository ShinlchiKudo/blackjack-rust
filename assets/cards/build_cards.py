#!/usr/bin/env python3
"""Build all 53 playing card images from the parts in `parts/`.

Usage (from assets/cards/):  python3 build_cards.py
Needs Python 3 with Pillow and numpy. Output: 52 faces `<rank>_<suit>.png` and `back.png`,
750 x 1050 pixels, PNG with rounded corners and a transparent background.
"""
import argparse
from pathlib import Path

import numpy as np
from PIL import Image, ImageChops, ImageDraw, ImageFilter, ImageFont

HERE = Path(__file__).resolve().parent

W, H = 750, 1050          # card size (5:7 like a poker card)
RADIUS = 36               # rounded corners
BACK_BORDER = 22          # white border on the back

RANKS = ["two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
         "jack", "queen", "king", "ace"]
INDEX = {"two": "2", "three": "3", "four": "4", "five": "5", "six": "6", "seven": "7",
         "eight": "8", "nine": "9", "ten": "10", "jack": "J", "queen": "Q", "king": "K", "ace": "A"}
SUITS = ["spades", "hearts", "diamonds", "clubs"]
RED = (196, 28, 36)
BLACK = (30, 33, 40)

# Pip layout of the number cards: (column, row); column 0 left, 1 middle, 2 right; row 0 top .. 1 bottom
PIPS = {
    2: [(1, 0), (1, 1)],
    3: [(1, 0), (1, .5), (1, 1)],
    4: [(0, 0), (2, 0), (0, 1), (2, 1)],
    5: [(0, 0), (2, 0), (1, .5), (0, 1), (2, 1)],
    6: [(0, 0), (2, 0), (0, .5), (2, .5), (0, 1), (2, 1)],
    7: [(0, 0), (2, 0), (1, .25), (0, .5), (2, .5), (0, 1), (2, 1)],
    8: [(0, 0), (2, 0), (1, .25), (0, .5), (2, .5), (1, .75), (0, 1), (2, 1)],
    9: [(0, 0), (2, 0), (0, 1/3), (2, 1/3), (1, .5), (0, 2/3), (2, 2/3), (0, 1), (2, 1)],
    10: [(0, 0), (2, 0), (1, 1/6), (0, 1/3), (2, 1/3), (0, 2/3), (2, 2/3), (1, 5/6), (0, 1), (2, 1)],
}
PIP_X = [228, 375, 522]
PIP_Y = (205, 845)
PIP_SIZE = 118
LOOK_OUT = 40             # so far the heads of the face cards look out of the frame


def key_out(path, screen):
    """Cut out a part generated on a plain green or magenta background."""
    a = np.asarray(Image.open(path).convert("RGB")).astype(np.int32)
    r, g, b = a[..., 0], a[..., 1], a[..., 2]
    if screen == "green":
        k = g - np.maximum(r, b)
    else:  # magenta
        k = np.minimum(r, b) - g
    alpha = np.clip((150 - k) * 255 // 100, 0, 255)
    spill = np.clip(k, 0, None)
    if screen == "green":
        g = g - spill                      # remove green fringe
    else:
        r, b = r - spill, b - spill        # remove magenta fringe
    img = Image.fromarray(np.dstack([r, g, b, alpha]).clip(0, 255).astype(np.uint8), "RGBA")
    alpha_ch = img.getchannel("A").filter(ImageFilter.MinFilter(3)).filter(ImageFilter.GaussianBlur(0.6))
    img.putalpha(alpha_ch)
    return img.crop(img.getbbox())


def fit(img, w, h):
    img = img.copy()
    img.thumbnail((w, h), Image.LANCZOS)
    return img


def with_shadow(canvas, img, x, y, strength=70, offset=(3, 6), blur=6):
    """Paste img at (x, y) with a soft drop shadow so it sits on the card."""
    sh = Image.new("RGBA", canvas.size, (0, 0, 0, 0))
    a = img.getchannel("A").point(lambda v: v * strength // 255)
    dark = Image.new("RGBA", img.size, (40, 30, 20, 0))
    dark.putalpha(a)
    sh.alpha_composite(dark, (x + offset[0], y + offset[1]))
    canvas.alpha_composite(sh.filter(ImageFilter.GaussianBlur(blur)))
    canvas.alpha_composite(img, (x, y))


def center_paste(canvas, img, cx, cy, shadow=True):
    x, y = int(cx - img.width / 2), int(cy - img.height / 2)
    if shadow:
        with_shadow(canvas, img, x, y)
    else:
        canvas.alpha_composite(img, (x, y))


def round_corners(card):
    m = Image.new("L", card.size, 0)
    ImageDraw.Draw(m).rounded_rectangle((0, 0, W - 1, H - 1), RADIUS, fill=255)
    card.putalpha(ImageChops.multiply(card.getchannel("A"), m))
    return card


def blank_face(tex):
    card = tex.crop((0, 0, W, H)).convert("RGBA")
    d = ImageDraw.Draw(card)
    d.rounded_rectangle((2, 2, W - 3, H - 3), RADIUS - 2, outline=(214, 200, 170, 255), width=3)
    return card


def draw_index(card, text, suit_img, color, font):
    """Value and small suit in the top-left corner, the same turned around in the bottom-right."""
    tile = Image.new("RGBA", (130, 230), (0, 0, 0, 0))
    d = ImageDraw.Draw(tile)
    size = 96 if len(text) == 1 else 84
    f = font.font_variant(size=size)
    try:
        f.set_variation_by_name("Bold")
    except Exception:
        pass
    bbox = d.textbbox((0, 0), text, font=f)
    tw = bbox[2] - bbox[0]
    d.text(((tile.width - tw) / 2 - bbox[0], 6 - bbox[1]), text, font=f, fill=color + (255,))
    small = fit(suit_img, 62, 62)
    tile.alpha_composite(small, ((tile.width - small.width) // 2, 6 + (bbox[3] - bbox[1]) + 16))
    card.alpha_composite(tile, (24, 30))
    card.alpha_composite(tile.rotate(180), (W - 24 - tile.width, H - 30 - tile.height))


def without_specks(portrait):
    """Keep only the figure. Cutting out the background leaves small specks around it."""
    alpha = portrait.getchannel("A")
    solid = alpha.point(lambda v: 255 if v > 100 else 0)
    # Fill from the middle of the picture: everything connected with it is the figure.
    ImageDraw.floodfill(solid, (portrait.width // 2, portrait.height // 2), 128)
    figure = solid.point(lambda v: 255 if v == 128 else 0)
    # Three pixels more, so the soft edge of the figure stays.
    near = figure.filter(ImageFilter.MaxFilter(7))
    portrait = portrait.copy()
    portrait.putalpha(ImageChops.darker(alpha, near))
    return portrait


def portrait_frame(card, portrait):
    """A golden frame right on the card. The figure stands in it, and its head looks out at the top."""
    fw, fh = 500, 666
    x, y = (W - fw) // 2, (H - fh) // 2
    frame = Image.new("RGBA", (fw + 6, fh + 6), (0, 0, 0, 0))
    d = ImageDraw.Draw(frame)
    d.rounded_rectangle((0, 0, fw + 5, fh + 5), 28, outline=(196, 152, 58, 255), width=7)
    d.rounded_rectangle((7, 7, fw - 2, fh - 2), 22, outline=(240, 205, 120, 255), width=2)
    with_shadow(card, frame, x - 3, y - 3, strength=90, offset=(3, 6), blur=6)
    # Without the empty space above the head, every figure looks out equally far.
    top = portrait.getchannel("A").point(lambda v: 255 if v > 100 else 0).getbbox()[1]
    pic = portrait.crop((0, top, portrait.width, portrait.height))
    height = fh + LOOK_OUT
    width = round(pic.width * height / pic.height)
    pic = pic.resize((width, height), Image.LANCZOS)
    layer = Image.new("RGBA", card.size, (0, 0, 0, 0))
    with_shadow(layer, pic, (W - width) // 2, y - LOOK_OUT)
    # The frame cuts the figure off at the sides and at the bottom, but not at the top.
    m = Image.new("L", card.size, 0)
    d = ImageDraw.Draw(m)
    d.rounded_rectangle((x + 6, y + 6, x + fw - 7, y + fh - 7), 20, fill=255)
    d.rectangle((0, 0, W, y + 60), fill=255)
    layer.putalpha(ImageChops.multiply(layer.getchannel("A"), m))
    card.alpha_composite(layer)


def build_face(rank, suit, parts, font):
    card = blank_face(parts["face"])
    s = parts["suits"][suit]
    color = RED if suit in ("hearts", "diamonds") else BLACK
    draw_index(card, INDEX[rank], s, color, font)
    if rank in ("jack", "queen", "king"):
        portrait_frame(card, parts["portraits"][rank])
    elif rank == "ace":
        orn = fit(parts["ornament"], 560, 560)
        center_paste(card, orn, W / 2, H / 2, shadow=True)
        center_paste(card, fit(s, 230, 230), W / 2, H / 2 - 6)
    else:
        n = RANKS.index(rank) + 2
        pip = fit(s, PIP_SIZE, PIP_SIZE)
        for col, row in PIPS[n]:
            center_paste(card, pip, PIP_X[col], PIP_Y[0] + row * (PIP_Y[1] - PIP_Y[0]))
    return round_corners(card)


def build_back(parts):
    card = Image.new("RGBA", (W, H), (255, 255, 255, 255))
    b = BACK_BORDER
    inner = parts["back"].convert("RGBA").crop((0, 0, W - 2 * b, H - 2 * b))
    m = Image.new("L", inner.size, 0)
    ImageDraw.Draw(m).rounded_rectangle((0, 0, inner.width - 1, inner.height - 1), RADIUS - b // 2, fill=255)
    card.paste(inner, (b, b), m)
    logo = fit(parts["logo"], int(W * 0.72), int(H * 0.72))
    x, y = (W - logo.width) // 2, (H - logo.height) // 2
    glow = Image.new("L", (W, H), 0)
    glow.paste(logo.getchannel("A"), (x, y))
    glow = glow.filter(ImageFilter.GaussianBlur(40)).point(lambda v: int(v * 0.55))
    green = Image.new("RGBA", (W, H), (90, 255, 60, 0))
    green.putalpha(glow)
    card.alpha_composite(green)
    card.alpha_composite(logo, (x, y))
    return round_corners(card)


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--parts", default=HERE / "parts", type=Path)
    ap.add_argument("--font", default=HERE.parent / "fonts" / "Fredoka-Variable.ttf", type=Path)
    ap.add_argument("--out", default=HERE, type=Path)
    args = ap.parse_args()
    p = args.parts
    parts = {
        "face": Image.open(p / "face_texture.png"),
        "back": Image.open(p / "back_texture.png"),
        "suits": {s: key_out(p / f"suit_{s}.png", "green") for s in SUITS},
        "portraits": {
            r: without_specks(Image.open(p / f"portrait_{r}.png")) for r in ("jack", "queen", "king")
        },
        "ornament": key_out(p / "ace_ornament.png", "magenta"),
        "logo": key_out(p / "logo_3d.png", "magenta"),
    }
    font = ImageFont.truetype(str(args.font), 96)
    args.out.mkdir(parents=True, exist_ok=True)
    for suit in SUITS:
        for rank in RANKS:
            build_face(rank, suit, parts, font).save(args.out / f"{rank}_{suit}.png")
    build_back(parts).save(args.out / "back.png")
    print(f"53 cards written to {args.out}")


if __name__ == "__main__":
    main()
