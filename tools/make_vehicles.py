#!/usr/bin/env python3
"""ตัดรถ / พรอป / ต้นไม้ จาก reference/props sheet → assets/props.png + src/prop_sprite_data.rs

วิธี: แบ่งเป็น group (พิกัดหยาบจากภาพต้นแบบ) แล้ว split อัตโนมัติด้วย non-bg projection
ทีละแถว ทีละคอลัมน์ — ได้ item ชื่อ `group_r_c` (r=แถว, c=คอลัมน์ในกลุ่ม)

Output:
  assets/props.png            (RGBA atlas, shelf-packed)
  src/prop_sprite_data.rs     (pub const ITEMS: [(&str,x,y,w,h); N] + lookup)
"""
import os
import sys

import numpy as np
from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SRC = os.path.join(ROOT, "reference/props/01-vehicles-props-veg-arch-v01.jpg")
OUT_PNG = os.path.join(ROOT, "assets/props.png")
OUT_RS = os.path.join(ROOT, "src/prop_sprite_data.rs")
ATLAS_W = 1024

GROUPS = {
    # ---- vehicles (band y~110-245) ----
    "sedan":   (45, 110, 350, 245),
    "police":  (355, 110, 575, 245),
    "van":     (578, 110, 758, 245),
    "pickup":  (760, 110, 952, 245),
    "moto":    (955, 110, 1102, 245),
    # ---- props (band y~275-395) ----
    "trash":   (45, 272, 225, 396),
    "lamp":    (228, 272, 382, 396),
    "hydrant": (388, 272, 502, 396),
    "bench":   (505, 272, 685, 396),
    "cone":    (688, 272, 845, 396),
    "lamp":    (228, 272, 382, 396),
    # ---- trees (band y~415-560) ----
    "oak":     (45, 412, 265, 562),
    "palm":    (268, 412, 398, 562),
    "pine":    (402, 412, 555, 562),
    "bushes":  (558, 412, 868, 562),
    "stree":   (872, 412, 1025, 562),
}


def nonbg_mask(band: np.ndarray) -> np.ndarray:
    r = band[..., 0].astype(int)
    b = band[..., 2].astype(int)
    mean = band.mean(axis=2)
    bg = (b > r + 12) & (b > 45) & (mean < 135)
    return ~bg


def runs_of(prof: np.ndarray, min_len: int, min_v: int) -> list[tuple[int, int]]:
    out, s = [], None
    for i, v in enumerate(prof):
        if v >= min_v and s is None:
            s = i
        elif v < min_v and s is not None:
            if i - s >= min_len:
                out.append((s, i))
            s = None
    if s is not None and len(prof) - s >= min_len:
        out.append((s, len(prof)))
    return out


def split_group(img: np.ndarray, rect: tuple,
                row_min: tuple = (6, 2), col_min: tuple = (12, 3)) -> list[tuple[int, int, int, int]]:
    """คืนลิสต์ (x0,y0,x1,y1) ต่อชิ้น ด้วย connected components บน non-bg mask
    (ของชิ้นไม่แตะกัน → bbox ตรงเป๊ะ — ใช้แทน projection ที่ merge แถว/คอลัมน์)"""
    from collections import deque
    x0, y0, x1, y1 = rect
    band = img[y0:y1, x0:x1]
    mask = nonbg_mask(band)
    h, w = mask.shape
    seen = np.zeros((h, w), dtype=bool)
    cells = []
    for sy in range(h):
        for sx in range(w):
            if mask[sy, sx] and not seen[sy, sx]:
                q = deque([(sy, sx)]); seen[sy, sx] = True
                minx = maxx = sx; miny = maxy = sy; n = 0
                while q:
                    cy, cx = q.popleft(); n += 1
                    minx = min(minx, cx); maxx = max(maxx, cx)
                    miny = min(miny, cy); maxy = max(maxy, cy)
                    for dy in (-1, 0, 1):
                        for dx in (-1, 0, 1):
                            ny, nx = cy + dy, cx + dx
                            if 0 <= ny < h and 0 <= nx < w and mask[ny, nx] and not seen[ny, nx]:
                                seen[ny, nx] = True; q.append((ny, nx))
                bw, bh = maxx - minx + 1, maxy - miny + 1
                if n < 350 or bw < 12 or bh < 16 or bw > 230 or bh > 170:
                    continue
                cells.append((x0 + minx, y0 + miny, x0 + maxx + 1, y0 + maxy + 1))
    cells.sort(key=lambda b: (b[1] // 30, b[0]))   # row-major: บน-ล่าง แล้ว ซ้าย-ขวา
    return cells


def cut_cell(img: np.ndarray, box: tuple, pad: int = 2) -> np.ndarray | None:
    x0, y0, x1, y1 = box
    x0, y0 = max(0, x0 - pad), max(0, y0 - pad)
    x1, y1 = min(img.shape[1], x1 + pad), min(img.shape[0], y1 + pad)
    cell = img[y0:y1, x0:x1]
    # bg flood จากขอบ (กันรอย halo) — น้ำเงินเท่านั้นที่ผ่าน
    h, w, _ = cell.shape
    bg = nonbg_mask(cell)
    # ทำให้ mask เป็น bg จริง (กลับด้าน): flood บนพื้นที่ non-bg ที่ติดขอบ
    from collections import deque
    seen = np.zeros((h, w), dtype=bool)
    q = deque()
    for x in range(w):
        for y in (0, h - 1):
            if bg[y, x] and not seen[y, x]:
                seen[y, x] = True; q.append((y, x))
    for y in range(h):
        for x in (0, w - 1):
            if bg[y, x] and not seen[y, x]:
                seen[y, x] = True; q.append((y, x))
    while q:
        cy, cx = q.popleft()
        for dy, dx in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            ny, nx = cy + dy, cx + dx
            if 0 <= ny < h and 0 <= nx < w and bg[ny, nx] and not seen[ny, nx]:
                seen[ny, nx] = True; q.append((ny, nx))
    alpha = np.where(seen, 0, 255).astype(np.uint8)
    rgba = np.dstack([cell, alpha])
    ys, xs = np.nonzero(alpha)
    if len(ys) == 0:
        return None
    rgba = rgba[ys.min():ys.max() + 1, xs.min():xs.max() + 1]
    # despeckle: แถว/คอลัมน์ที่มี alpha ≤2 px = รอยเปื้อนคนละชิ้น → ตัดทิ้ง
    for _ in range(30):
        a = rgba[..., 3]
        cols = (a > 0).sum(axis=0)
        rows = (a > 0).sum(axis=1)
        cut_c = np.nonzero(cols <= 2)[0]
        cut_r = np.nonzero(rows <= 2)[0]
        if len(cut_c) == 0 and len(cut_r) == 0:
            break
        keep_c = cols > 2
        keep_r = rows > 2
        if not keep_c.any() or not keep_r.any():
            break
        rgba = rgba[np.ix_(keep_r, keep_c)]
    return rgba


def main() -> int:
    img = np.asarray(Image.open(SRC).convert("RGB"))
    items: list[tuple[str, np.ndarray]] = []
    for gname, rect in GROUPS.items():
        boxes = split_group(img, rect)
        for i, box in enumerate(boxes):
            cell = cut_cell(img, box)
            if cell is None:
                continue
            h, w, _ = cell.shape
            if w > 220 or h > 160:          # กันกลุ่มที่ split ไม่ออก (รวมก้อน)
                print(f"WARN {gname}_{i} too big {w}x{h}")
                continue
            items.append((f"{gname}_0_{i}", cell))
        print(f"{gname}: {len(boxes)} boxes")

    # ---- แยกรถที่ซ้อนกันแนวตั้ง (component เดียวแต่เห็น2คัน: h > 1.7w) ----
    extra = []
    for name, cell in items:
        h, w, _ = cell.shape
        if h > 1.7 * w and h > 80:
            a = (cell[..., 3] > 0).sum(axis=1)
            mid0, mid1 = int(h * 0.32), int(h * 0.68)
            gap = mid0 + int(np.argmin(a[mid0:mid1]))
            if a[gap] <= 3:
                top, bot = cell[:gap], cell[gap:]
                for part, suffix in ((top, ""), (bot, "b")):
                    ys, xs = np.nonzero(part[..., 3])
                    if len(ys) == 0:
                        continue
                    part = part[ys.min():ys.max() + 1, xs.min():xs.max() + 1]
                    extra.append((f"{name}{suffix}", part))
                continue
        extra.append((name, cell))
    items = extra

    # ---- tint เพิ่ม: taxi (เหลือง) / sports (แดง) จาก sedan top-down ----
    def tint_body(car: np.ndarray, rgb: tuple) -> np.ndarray:
        out = car.copy()
        r, g, b = car[..., 0].astype(int), car[..., 1].astype(int), car[..., 2].astype(int)
        body = (np.minimum(np.minimum(r, g), b) > 130) & ((np.maximum(np.maximum(r, g), b) - np.minimum(np.minimum(r, g), b)) < 48)
        lum = (r * 3 + g * 6 + b) // 10
        tr, tg, tb = rgb
        for chan, tv in ((0, tr), (1, tg), (2, tb)):
            ch = out[..., chan]
            nv = np.clip(tv * lum // 235, 0, 255)
            m = body & (car[..., 3] > 0)
            ch[m] = nv[m].astype(np.uint8)
        return out

    base_sedan = next((c for n, c in items if n == "sedan_0_0"), None)
    if base_sedan is not None:
        items.append(("sedan_taxi", tint_body(base_sedan, (0xe8, 0xc0, 0x30))))
        items.append(("sedan_sports", tint_body(base_sedan, (0xd8, 0x43, 0x3c))))

    # ---- shelf pack ----
    x, y, row_h, placed = 4, 4, 0, []
    for name, cell in items:
        h, w, _ = cell.shape
        if x + w + 4 > ATLAS_W:
            x = 4
            y += row_h + 4
            row_h = 0
        placed.append((name, x, y, w, h, cell))
        x += w + 4
        row_h = max(row_h, h)
    atlas_h = y + row_h + 8
    atlas = np.zeros((atlas_h, ATLAS_W, 4), dtype=np.uint8)
    for name, px, py, w, h, cell in placed:
        atlas[py:py + h, px:px + w] = cell

    os.makedirs(os.path.dirname(OUT_PNG), exist_ok=True)
    Image.fromarray(atlas, "RGBA").save(OUT_PNG)
    print(f"wrote {OUT_PNG} {ATLAS_W}x{atlas_h} ({os.path.getsize(OUT_PNG)} bytes), "
          f"{len(placed)} items")

    lines = []
    for name, px, py, w, h, _ in placed:
        lines.append(f'    ("{name}", {px}, {py}, {w}, {h}),')
    rs = f"""// AUTO-GENERATED โดย tools/make_characters/vehicles script — ห้ามแก้มือ.
// Atlas: assets/props.png ({ATLAS_W}x{atlas_h})
// ชื่อ item = `group_r_c` (ดูรายการด้านล่าง)

pub const PROPS_ATLAS_W: u16 = {ATLAS_W};
pub const PROPS_ATLAS_H: u16 = {atlas_h};

/// (name, x, y, w, h) บน atlas
pub const PROP_ITEMS: [(&str, u16, u16, u16, u16); {len(placed)}] = [
{chr(10).join(lines)}
];

/// หา item ตามชื่อ (linear scan — N เล็ก)
pub fn prop_cell(name: &str) -> Option<(u16, u16, u16, u16)> {{
    PROP_ITEMS.iter().find(|i| i.0 == name).map(|i| (i.1, i.2, i.3, i.4))
}}
"""
    with open(OUT_RS, "w") as fh:
        fh.write(rs)
    print(f"wrote {OUT_RS}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
