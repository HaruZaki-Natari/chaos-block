#!/usr/bin/env python3
"""Cuts the characters out of the reference sheets.

Writes assets/characters.png, assets/portraits.png and src/sprite_data.rs.
v0.6: appends full-body punch and blade frames (4 dirs x 4 phases each).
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
        # teal ของแผ่นเดิม หรือ เทาของภาพ generate (กางเกงยีนส์เข้ม mx-mn ใหญ่ ไม่โดน)
        hue = ((g >= r + 4) & (b - g < 22)) | ((mx - mn < 40) & (b - r < 10))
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


def _line(px, a, b, th, color):
    """เส้นหนา (midpoint) ลงบนสี — ไม่แตะ alpha (วาดทับเฟรมอยู่แล้ว)"""
    x0, y0 = a
    x1, y1 = b
    n = int(max(abs(x1 - x0), abs(y1 - y0))) + 1
    for i in range(n):
        t = i / max(1, n - 1)
        cx, cy = int(round(x0 + (x1 - x0) * t)), int(round(y0 + (y1 - y0) * t))
        for dy in range(-th, th + 1):
            for dx in range(-th, th + 1):
                if dx * dx + dy * dy <= th * th:
                    yy, xx = cy + dy, cx + dx
                    if 0 <= yy < px.shape[0] and 0 <= xx < px.shape[1]:
                        px[yy, xx, :3] = color
                        px[yy, xx, 3] = 255


def sample_colors(body):
    """(สีเสื้อ, สีผิว) จากเฟรมยืน — band torso ไม่ใช่ผิว/ผม (กันสีผิด)"""
    a = body[..., 3]
    ys, xs = np.nonzero(a)
    top, bot = ys.min(), ys.max()
    left, right = xs.min(), xs.max()
    from collections import Counter
    band = body[top + int((bot - top) * 0.34): top + int((bot - top) * 0.50), left:right]
    cnt = Counter()
    for r, g, b in band[band[..., 3] > 0][:, :3]:
        r, g, b = int(r), int(g), int(b)
        mean = (r + g + b) // 3
        if 55 < mean < 210 and not (r > b + 20 and r > g + 10) and (g >= r - 5 or b >= r - 5):
            cnt[(r, g, b)] += 1
    shirt = cnt.most_common(1)[0][0] if cnt and cnt.most_common(1)[0][1] > 4 else (120, 130, 130)
    if sum(shirt) / 3 < 90:
        shirt = (109, 119, 120)
    head = body[top: top + max(6, (bot - top) // 4)]
    cnt2 = Counter()
    for r, g, b in head[head[..., 3] > 0][:, :3]:
        r, g, b = int(r), int(g), int(b)
        if r > 150 and r > b + 25 and g > 90:
            cnt2[(r, g, b)] += 1
    skin = cnt2.most_common(1)[0][0] if cnt2 else (235, 195, 155)
    return shirt, skin


def punch_frame(body, dv, phase, shirt, skin):
    """แขนต่อยลงบนเฟรมยืน — 0 windup, 1 jab, 2 impact, 3 recover (ทั้งตัว ไม่ใช่แขนลอย)"""
    img = body.copy()
    h, w, _ = img.shape
    ys, xs = np.nonzero(img[..., 3])
    top, bot = ys.min(), ys.max()
    cx = (xs.min() + xs.max()) // 2
    sy = top + int((bot - top) * 0.32)
    dx, dy = dv
    px_, py_ = -dy, dx
    reach = [6, 14, 16, 9][phase]
    back = 3 if phase == 0 else 0
    sh = (cx + px_ * 4 - dx * back, sy - dy * back)
    fist = (sh[0] + dx * reach + px_, sh[1] + dy * reach + py_)
    dark = (21, 18, 26)
    _line(img, sh, fist, 3, dark)
    mid = (sh[0] + (fist[0] - sh[0]) * 0.55, sh[1] + (fist[1] - sh[1]) * 0.55)
    _line(img, sh, mid, 2, shirt)
    _line(img, mid, fist, 2, skin)
    for oy in (-1, 0, 1, 2):
        for ox in (-1, 0, 1, 2):
            fx, fy = int(fist[0]) + ox, int(fist[1]) + oy
            if 0 <= fy < h and 0 <= fx < w:
                img[fy, fx, :3] = dark if (ox in (-1, 2) or oy in (-1, 2)) else skin
                img[fy, fx, 3] = 255
    return img


def blade_frame(body, dv, phase, shirt, skin):
    """แขนถือดาบ — 0 windup, 1 slash, 2 ฟันสุด, 3 recover (ฟีลต่างจากชก)"""
    img = body.copy()
    h, w, _ = img.shape
    ys, xs = np.nonzero(img[..., 3])
    top, bot = ys.min(), ys.max()
    cx = (xs.min() + xs.max()) // 2
    sy = top + int((bot - top) * 0.32)
    dx, dy = dv
    px_, py_ = -dy, dx
    reach = [4, 11, 15, 7][phase]
    back = 3 if phase == 0 else 0
    sh = (cx + px_ * 4 - dx * back, sy - dy * back)
    hand = (sh[0] + dx * reach + px_, sh[1] + dy * reach + py_)
    dark = (21, 18, 26)
    steel = (216, 222, 232)
    _line(img, sh, hand, 3, dark)
    mid = (sh[0] + (hand[0] - sh[0]) * 0.5, sh[1] + (hand[1] - sh[1]) * 0.5)
    _line(img, sh, mid, 2, shirt)
    _line(img, mid, hand, 2, skin)
    bdir = [(-dx + px_ * 0.6, -dy + py_ * 0.6), (dx + px_ * 0.3, dy + py_ * 0.3),
            (dx, dy), (dx * 0.4 + px_ * 0.5, dy * 0.4 + py_ * 0.5 + 0.7)][phase]
    bl = 13 if phase in (1, 2) else 10
    n = max(abs(bdir[0]), abs(bdir[1]), 1e-6)
    tip = (hand[0] + bdir[0] / n * bl, hand[1] + bdir[1] / n * bl)
    _line(img, hand, tip, 2, dark)
    _line(img, hand, tip, 1, steel)
    hilt = (hand[0] - bdir[0] / n * 3, hand[1] - bdir[1] / n * 3)
    _line(img, hilt, hand, 1, (90, 70, 46))
    return img


def neutral_index(frames):
    """เลือกเฟรมยืนที่เท้าชิดที่สุด (lower-half แคบสุด) — กันยืนค้างท่าก้าวเดิน"""
    best, bi = 10**9, 0
    for i, f in enumerate(frames):
        a = np.array(f)[..., 3] > 0
        rows = np.nonzero(a.any(1))[0]
        if len(rows) == 0:
            continue
        low = a[rows[0] + int((rows[-1] - rows[0]) * 0.6):]
        xs = np.nonzero(low.any(0))[0]
        width = int(xs.max() - xs.min()) if len(xs) else 0
        if width < best:
            best, bi = width, i
    return bi


def frames_for(anim, dirs, female):
    pfx = "f_" if female else ""
    def load(name, r, c):
        """โหลดเซลล์ภาพ generate — ถ้าไม่ใช่ขนาดเฟรม (80×72) ให้ย่อเนื้อหาสูง STAND แล้ววางเท้าที่ BASE"""
        p = f"gen/base/{pfx}{name}_r{r}c{c}.png"
        if not os.path.exists(p):
            p = f"gen/base/{name}_r{r}c{c}.png"
        im = Image.open(p).convert("RGBA")
        if im.size != (FW, FH):
            k = STAND / max(1, im.height)
            im2 = im.resize((max(1, round(im.width * k)), STAND), Image.LANCZOS)
            out_im = Image.new("RGBA", (FW, FH))
            out_im.paste(im2, (FW // 2 - im2.width // 2, BASE - im2.height), im2)
            return out_im
        return Image.fromarray(np.array(im))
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
    if os.path.exists(f"gen/base/{pfx}plain_walk_r0c0.png"):
        # 0-15: เดินมือเปล่า — 2 เฟรมตรงข้าม (A=ขวานำ B=ซ้ายนำ) pad เป็น [A,B,A,B]
        #   เพื่อให้สลับขากันจริงตอนแอนิเมต (frame_of ใช้ phase 0-3 เหมือนเดิม)
        out = []
        for r in range(4):
            a = load(f"{pfx}plain_walk", r, 0)
            b = load(f"{pfx}plain_walk", r, 1)
            out += [a, b, a, b]
    else:
        out = [place(scaled(i, k), (0.0, 0.45)) for row in frames for i in row]
    # 16-18: attack in direction N, S, E
    y = walk_y[3]
    out += [place(scaled(grab(dirs, x + 3, y + 3, x + 61, y + 64), k), (0.8, 1.0)) for x in (1060, 1129, 1198)]
    # 19-22 pick up, 23-28 bat swing (bigger art on the animation sheet)
    xs = [377 + round(100.4 * i) for i in range(6)]
    wy, sy, py = [(76, 183, 290), (414, 521, 628)][f]
    k2 = STAND / np.median([grab(anim, x + 4, wy + 4, x + 90, wy + 88).height for x in xs])
    out += [place(scaled(grab(anim, x + 4, py + 4, x + 90, py + 88), k2), (0.85, 1.0)) for x in xs[:4]]
    if os.path.exists(f"gen/base/{pfx}bat_swing_r0c0.png"):
        # 23-28: หวดไม้จากภาพ generate — โมเดลวาด4 เฟรม (padding 2 เซลล์ท้ายให้เลขคงเดิม; frame_of ใช้4)
        b6 = [load(f"{pfx}bat_swing", 0, c) for c in range(4)]
        out += b6 + [b6[0], b6[1]]
    else:
        out += [place(scaled(grab(anim, x + 3, sy + 3, x + 91, sy + 88, x == xs[3]), k2), (0.85, 1.0)) for x in xs]
    # 29-44 punch, 45-60 blade: ท่าเต็มตัว 4 ทิศ x 4 เฟรม (ไม่ใช่แขนลอย)
    assert len(out) == 29, len(out)
    bodies = [np.array(out[i]) for i in (0, 4, 9, 12)]   # idle ของ N, S, E, SE
    shirt, skin = sample_colors(bodies[1])
    dirs4 = [(0, -1), (0, 1), (1, 0), (1, 1)]
    have_gen = os.path.exists(f"gen/base/{'f_' if female else ''}punch_r0c0.png")
    if have_gen:
        for r in range(4):
            for c in range(4):
                out.append(load(f"{'f_' if female else ''}punch", r, c))
    else:
        for b, dv in zip(bodies, dirs4):
            for ph in range(4):
                out.append(Image.fromarray(punch_frame(b, dv, ph, shirt, skin)))
    if os.path.exists(f"gen/base/{'f_' if female else ''}blade_swing_r0c0.png"):
        for r in range(4):
            for c in range(4):
                out.append(load(f"{'f_' if female else ''}blade_swing", r, c))
    else:
        for b, dv in zip(bodies, dirs4):
            for ph in range(4):
                out.append(Image.fromarray(blade_frame(b, dv, ph, shirt, skin)))
    # 61-108: ชุดถืออาวุธ — ภาพ generate จริง (tools/import_gen.py → gen/base/)
    #   61-76 bat | 77-92 blade | 93-108 gun (4 ทิศ x 4 เฟรม) อาวุธอยู่ในมือตัวละคร
    for kind in ("bat_walk", "blade_walk", "gun_walk"):
        # 2 เฟรมตรงข้าม pad [A,B,A,B] — สลับขากันจริงตอนแอนิเมต
        for r in range(4):
            a = load(kind, r, 0)
            b = load(kind, r, 1)
            out += [a, b, a, b]
    assert len(out) == 109, len(out)
    return out


def main():
    anim = np.asarray(Image.open(ANIM).convert("RGB"))
    dirs = np.asarray(Image.open(DIRS).convert("RGB"))
    sets = [frames_for(anim, dirs, False), frames_for(anim, dirs, True)]
    n = len(sets[0])
    # เฟรมยืนเท้าชิดของแต่ละทิศ (N,S,E,SE) แยกตามชุด — หยุดเดินแล้วไม่ค้างท่าก้าว
    def idle_of(base):
        return [neutral_index(list(sets[0][base + d * 4: base + d * 4 + 4])) for d in range(4)]
    idle = idle_of(0)
    idle_bat, idle_blade, idle_gun = idle_of(61), idle_of(77), idle_of(93)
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
pub const F_PUNCH_N: usize = 29;
pub const F_PUNCH_S: usize = 33;
pub const F_PUNCH_E: usize = 37;
pub const F_PUNCH_SE: usize = 41;
pub const F_BLADE_N: usize = 45;
pub const F_BLADE_S: usize = 49;
pub const F_BLADE_E: usize = 53;
pub const F_BLADE_SE: usize = 57;
pub const F_BAT_W: usize = 61;
pub const F_BLADE_W: usize = 77;
pub const F_GUN_W: usize = 93;
/// offset เฟรมยืนเท้าชิดในชุด 4 ทิศ (0..3 = N,S,E,SE) แยกตามชุดเฟรม
pub const IDLE_PLAIN: [usize; 4] = [{idle[0]}, {idle[1]}, {idle[2]}, {idle[3]}];
pub const IDLE_BAT: [usize; 4] = [{idle_bat[0]}, {idle_bat[1]}, {idle_bat[2]}, {idle_bat[3]}];
pub const IDLE_BLADE: [usize; 4] = [{idle_blade[0]}, {idle_blade[1]}, {idle_blade[2]}, {idle_blade[3]}];
pub const IDLE_GUN: [usize; 4] = [{idle_gun[0]}, {idle_gun[1]}, {idle_gun[2]}, {idle_gun[3]}];

/// Atlas pixel of (gender 0=M 1=F, shirt variant, frame).
pub fn char_cell(gender: usize, variant: usize, frame: usize) -> (u16, u16) {{
    let row = (gender.min(1) * CHAR_VARIANTS + variant.min(CHAR_VARIANTS - 1)) as u16;
    ((frame.min(CHAR_ROW_LEN - 1) as u16) * CHAR_FW, row * CHAR_FH)
}}
""")


if __name__ == "__main__":
    main()
