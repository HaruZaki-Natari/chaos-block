#!/usr/bin/env python3
"""Cuts the characters out of the reference sheets.

Writes assets/characters.png, assets/portraits.png and src/sprite_data.rs.
Needs: pillow numpy scipy opencv-python-headless (the outputs are committed, CI does not run this).
"""
import os

import cv2
import numpy as np
from PIL import Image
from scipy import ndimage as nd

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ANIM = os.path.join(ROOT, "reference/character/02-animation-sheet-v01.jpg")
DIRS = os.path.join(ROOT, "reference/character/03-8dir-sheet-v01.jpg")

FW, FH, BASE = 80, 72, 70     # frame size and feet baseline
STAND = 56                    # standing height in atlas pixels
VARIANTS = 14
SWATCHES = [(0xf2, 0xf2, 0xf2), (0x1c, 0x1c, 0x22), (0x6b, 0x42, 0x26), (0xb8, 0x32, 0x32),
            (0xe8, 0x84, 0x2c), (0xd9, 0xbd, 0x3c), (0x5a, 0x8f, 0x3c), (0x3c, 0x8f, 0xc0),
            (0x2f, 0x4f, 0x7a), (0x6a, 0x3f, 0x8f), (0xc4, 0x5a, 0x9e), (0xb0, 0x7a, 0x55),
            (0xe3, 0xc2, 0x9f), (0x6e, 0x6e, 0x74)]


def matte(cell, swoosh=False):
    """Foreground mask of one sheet cell. The jeans are close to the blue background,
    so the dark outline is used to keep them."""
    border = np.concatenate([cell[0:3].reshape(-1, 3), cell[:, 0:3].reshape(-1, 3), cell[:, -3:].reshape(-1, 3)])
    lab = cv2.cvtColor(cell, cv2.COLOR_RGB2LAB).astype(float)
    bl = cv2.cvtColor(np.uint8([[np.median(border, 0)]]), cv2.COLOR_RGB2LAB).astype(float)[0, 0]
    d = np.sqrt(((lab - bl) ** 2 * [0.6, 2, 2]).sum(2))
    core = nd.binary_fill_holes(nd.binary_closing((d > 22) | (lab[..., 0] < bl[0] - 14)))
    mask = np.full(cell.shape[:2], cv2.GC_PR_BGD, np.uint8)
    mask[core] = cv2.GC_PR_FGD
    mask[nd.binary_erosion(core, iterations=4)] = cv2.GC_FGD
    mask[:2] = mask[-2:] = cv2.GC_BGD
    mask[:, :2] = mask[:, -2:] = cv2.GC_BGD
    cv2.setRNGSeed(1)
    cv2.grabCut(cell[..., ::-1].copy(), mask, None, np.zeros((1, 65)), np.zeros((1, 65)), 5, cv2.GC_INIT_WITH_MASK)
    fg = nd.binary_fill_holes((mask == cv2.GC_FGD) | (mask == cv2.GC_PR_FGD))
    # open the background-coloured gap between the legs again
    rows = np.nonzero(fg.any(1))[0]
    low = np.zeros_like(fg)
    low[rows[0] + int((rows[-1] - rows[0]) * 0.72):] = True
    gap, count = nd.label(low & (d < 9) & (lab[..., 0] > bl[0] - 5))  # solid gaps only, no speckles
    fg &= ~np.isin(gap, [i + 1 for i in range(count) if (gap == i + 1).sum() >= 10])
    if swoosh:  # the swing arc encloses background that must stay see-through
        area = np.zeros_like(fg)
        area[: rows[0] + int((rows[-1] - rows[0]) * 0.68), fg.shape[1] // 2:] = True
        fg &= ~(area & (d < 11) & (lab[..., 0] > bl[0] - 6))
    lbl, n = nd.label(fg)
    size = nd.sum(fg, lbl, range(1, n + 1))
    return np.isin(lbl, [i + 1 for i in range(n) if size[i] >= max(20, size.max() * 0.06)])


def grab(src, x0, y0, x1, y1, swoosh=False):
    cell = np.ascontiguousarray(src[y0:y1, x0:x1])
    a = matte(cell, swoosh)
    ys, xs = np.nonzero(a)
    rgba = np.dstack([cell, (a * 255).astype(np.uint8)])
    return Image.fromarray(rgba[ys.min():ys.max() + 1, xs.min():xs.max() + 1])


def scaled(img, k):
    if abs(k - 1) < 0.02:
        return img
    out = np.array(img.resize((max(1, round(img.width * k)), max(1, round(img.height * k))), Image.LANCZOS))
    out[..., 3] = np.where(out[..., 3] > 110, 255, 0)
    return Image.fromarray(out)


def place(img, anchor_band):
    """Feet on the baseline; horizontally centred on the given band of the body."""
    a = np.array(img)[..., 3] > 0
    lo, hi = int(img.height * anchor_band[0]), max(int(img.height * anchor_band[1]), 1)
    cx = int(np.nonzero(a[lo:hi])[1].mean())
    out = Image.new("RGBA", (FW, FH))
    out.paste(img, (FW // 2 - cx, BASE - img.height), img)
    return out


def shirt_mask(a, female, rng):
    r, g, b = (a[..., i].astype(int) for i in range(3))
    mx, mn = np.maximum(np.maximum(r, g), b), np.minimum(np.minimum(r, g), b)
    op = a[..., 3] > 0
    rows = np.nonzero(op.any(1))[0]
    if len(rows) == 0:
        return op
    top, h = rows[0], rows[-1] - rows[0]
    band = np.zeros_like(op)
    band[top + int(h * rng[0]): top + int(h * rng[1])] = True
    if female:
        hue = (g >= r + 4) & (b - g < 22)          # teal shirt, not blue jeans
    else:
        hue = (mx - mn < 40) & (b - r < 10)        # grey-brown shirt
    return op & band & hue & (mx > 48) & (mx < 185)


def retint(img, female, target, band=(0.45, 0.80)):
    a = np.array(img)
    m = shirt_mask(a, female, band)
    if m.any():
        lum = a[..., :3].astype(float) @ [0.3, 0.6, 0.1]
        k = lum[m] / max(1.0, np.median(lum[m]))
        a[m, :3] = np.clip(np.outer(k, target) + 6, 0, 255).astype(np.uint8)
    return Image.fromarray(a)


def frames_for(anim, dirs, female):
    f = 1 if female else 0
    walk_y = [[112, 185, 258, 331], [434, 507, 581, 654]][f]
    frames = []
    # 0-15: walk N, S, E, SE
    stand_h = None
    for di, y in enumerate(walk_y):
        row = [grab(dirs, x + 4, y + 4, x + 59, y + 63) for x in (603, 672, 741, 810)]
        if di == 1:
            stand_h = np.median([i.height for i in row])
        if di == 3:  # the first diagonal frame looks the other way
            row[0] = row[0].transpose(Image.FLIP_LEFT_RIGHT)
        frames.append(row)
    k = STAND / stand_h
    out = [place(scaled(i, k), (0.0, 0.45)) for row in frames for i in row]
    # 16-18: attack in direction N, S, E
    y = walk_y[3]
    out += [place(scaled(grab(dirs, x + 3, y + 3, x + 61, y + 64), k), (0.8, 1.0)) for x in (1060, 1129, 1198)]
    # 19-22 pick up, 23-28 bat swing (bigger art on the animation sheet)
    xs = [377 + round(100.4 * i) for i in range(6)]
    wy, sy, py = [(76, 183, 290), (414, 521, 628)][f]
    k2 = STAND / np.median([grab(anim, x + 4, wy + 4, x + 90, wy + 88).height for x in xs])
    out += [place(scaled(grab(anim, x + 4, py + 4, x + 90, py + 88), k2), (0.85, 1.0)) for x in xs[:4]]
    out += [place(scaled(grab(anim, x + 3, sy + 3, x + 91, sy + 88, x == xs[3]), k2), (0.85, 1.0)) for x in xs]
    return out


def main():
    anim = np.asarray(Image.open(ANIM).convert("RGB"))
    dirs = np.asarray(Image.open(DIRS).convert("RGB"))
    sets = [frames_for(anim, dirs, False), frames_for(anim, dirs, True)]
    n = len(sets[0])
    atlas = Image.new("RGBA", (n * FW, 2 * VARIANTS * FH))
    for g, frames in enumerate(sets):
        for v, sw in enumerate(SWATCHES):
            for i, fr in enumerate(frames):
                atlas.paste(retint(fr, g == 1, sw), (i * FW, (g * VARIANTS + v) * FH))
    atlas.save(os.path.join(ROOT, "assets/characters.png"), optimize=True)

    # big portraits for the menu and the creator
    big = [grab(anim, 82, 82, 246, 336), grab(anim, 82, 440, 246, 700)]
    for i, img in enumerate(big):  # drop the dark ground shadow
        a = np.array(img)
        low = np.zeros(a.shape[:2], bool)
        low[int(a.shape[0] * 0.86):] = True
        c = a[..., :3].astype(int)
        a[low & (c[..., 2] > c[..., 0] + 10) & (c.sum(-1) < 240), 3] = 0
        ys, xs = np.nonzero(a[..., 3])
        big[i] = Image.fromarray(a[: ys.max() + 1, xs.min(): xs.max() + 1])
    pw, ph = max(i.width for i in big), max(i.height for i in big)
    sheet = Image.new("RGBA", (pw * VARIANTS, ph * 2))
    for g, img in enumerate(big):
        for v, sw in enumerate(SWATCHES):
            sheet.paste(retint(img, g == 1, sw, (0.33, 0.62)), (v * pw + (pw - img.width) // 2, g * ph + ph - img.height))
    sheet.save(os.path.join(ROOT, "assets/portraits.png"), optimize=True)

    with open(os.path.join(ROOT, "src/sprite_data.rs"), "w") as fh:
        fh.write(f"""// AUTO-GENERATED by tools/make_characters.py - do not edit.
pub const CHAR_FW: u16 = {FW};
pub const CHAR_FH: u16 = {FH};
pub const CHAR_BASE: u16 = {BASE};
pub const CHAR_VARIANTS: usize = {VARIANTS};
pub const CHAR_ROW_LEN: usize = {n};
pub const PORTRAIT_W: u16 = {pw};
pub const PORTRAIT_H: u16 = {ph};

pub const F_WALK_N: usize = 0;
pub const F_WALK_S: usize = 4;
pub const F_WALK_E: usize = 8;
pub const F_WALK_SE: usize = 12;
pub const F_ATK_N: usize = 16;
pub const F_ATK_S: usize = 17;
pub const F_ATK_E: usize = 18;
pub const F_PICK: usize = 19;
pub const F_BAT: usize = 23;

/// Atlas pixel of (gender 0=M 1=F, shirt variant, frame).
pub fn char_cell(gender: usize, variant: usize, frame: usize) -> (u16, u16) {{
    let row = (gender.min(1) * CHAR_VARIANTS + variant.min(CHAR_VARIANTS - 1)) as u16;
    ((frame.min(CHAR_ROW_LEN - 1) as u16) * CHAR_FW, row * CHAR_FH)
}}
""")
    prev = Image.new("RGBA", (15 * FW, 4 * FH), (60, 110, 60, 255))
    for g in range(2):
        for i, fr in enumerate(sets[g]):
            prev.alpha_composite(retint(fr, g == 1, SWATCHES[13 if g == 0 else 7]), ((i % 15) * FW, (g * 2 + i // 15) * FH))
    prev.resize((prev.width * 2, prev.height * 2), Image.NEAREST).save("/tmp/v/prev.png")
    sheet.save("/tmp/v/portraits.png")


if __name__ == "__main__":
    main()
