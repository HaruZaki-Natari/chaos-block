#!/usr/bin/env python3
"""ตัดกริดภาพ generate (พื้น magenta) → เซลล์เฟรม 80x72 ตรงแถว/ทิศ สำหรับ atlas
usage: python3 tools/import_gen.py   (อ่าน gen/*.png → เขียน gen/base/*_r{r}c{c}.png)
normalized: สูง STAND=56 ยืน BASE=70 กลางกรอบเหมือนเฟรมอื่น"""
import os
import numpy as np
from PIL import Image

FW, FH, BASE, STAND = 80, 72, 70, 56

# (ไฟล์ต้นทาง, ชื่อผลลัพธ์, แถว=ทิศ N,S,E,SE, คอลัมน์=เฟรม)
SETS = [
    ("gen/bat_walk.png",     "bat_walk",     4, 4),
    ("gen/blade_walk.png",   "blade_walk",   4, 4),
    ("gen/gun_walk.png",     "gun_walk",     4, 4),
    ("gen/f_bat_walk.png",   "f_bat_walk",   4, 4),
    ("gen/f_blade_walk.png", "f_blade_walk", 4, 4),
    ("gen/f_gun_walk.png",   "f_gun_walk",   4, 4),
    ("gen/plain_walk.png",   "plain_walk",   4, 4),
    ("gen/f_plain_walk.png", "f_plain_walk", 4, 4),
    ("gen/bat_swing.png",    "bat_swing",    1, 6),
    ("gen/f_bat_swing.png",  "f_bat_swing",  1, 6),
    ("gen/punch.png",        "punch",        4, 4),
    ("gen/blade_swing.png",  "blade_swing",  4, 4),
    ("gen/f_punch.png",      "f_punch",      4, 4),
    ("gen/f_blade_swing.png","f_blade_swing",4, 4),
]


def content_mask(im):
    """mask เนื้อตัวละคร: ตัดพื้น magenta + กันขอบชมพูค้าง (despill)"""
    r, g, b = im[..., 0].astype(int), im[..., 1].astype(int), im[..., 2].astype(int)
    dist = np.abs(im.astype(int) - np.array([255, 0, 255])).sum(2)
    m = dist > 120
    m &= ~((np.minimum(r, b) - g) > 20)   # ขอบชมพูค้างจากพื้น magenta = โปร่งใส
    return m


def grid_split(counts, expect, min_frac=0.04):
    """หารัน content; ถ้าตรง expect ใช้เลย — ถ้ามากกว่าเป็นเท่าตัว (เช่น 8 ช่อง คาด 4)
    ให้สุ่มรันแรกของแต่ละกลุ่ม (ภาพโมเดลวางเท่า ๆ กัน) — ไม่ตรงก็ fail"""
    thr = max(2, counts.max() * 0.02)
    runs, start = [], None
    for i, v in enumerate(list(counts) + [0]):
        hit = v > thr
        if hit and start is None:
            start = i
        elif not hit and start is not None:
            runs.append((start, i))
            start = None
    runs = [r for r in runs if (r[1] - r[0]) >= len(counts) * min_frac]
    if len(runs) == expect:
        return runs
    if len(runs) > expect and len(runs) % expect == 0:
        k = len(runs) // expect
        return [runs[i * k] for i in range(expect)]
    raise ValueError(f"layout ผิด: เจอ {len(runs)} ช่อง (คาด {expect})")


def to_frame(sub_rgb, sub_a):
    ys, xs = np.nonzero(sub_a)
    if len(ys) == 0:
        return None
    crop_rgb = sub_rgb[ys.min():ys.max() + 1, xs.min():xs.max() + 1]
    crop_a = sub_a[ys.min():ys.max() + 1, xs.min():xs.max() + 1]
    h, w = crop_a.shape
    sc = STAND / max(h, 1)
    nw, nh = max(1, round(w * sc)), max(1, round(h * sc))
    im2 = Image.fromarray(np.dstack([crop_rgb, crop_a.astype(np.uint8) * 255]))
    im2 = im2.resize((nw, nh), Image.NEAREST)
    out = Image.new("RGBA", (FW, FH), (0, 0, 0, 0))
    out.paste(im2, ((FW - nw) // 2, BASE - nh))
    return np.array(out)


def main():
    os.makedirs("gen/base", exist_ok=True)
    done = []
    for src, name, rows, cols in SETS:
        if not os.path.exists(src):
            print(f"skip {name}: {src} ยังไม่มี")
            continue
        im = np.array(Image.open(src).convert("RGB"))
        a = content_mask(im)
        H, W = im.shape[:2]
        try:
            if name.endswith("bat_swing"):
                # โมเดลมักวาด swing เป็น 4x4 เสมอ → uniform quarter + เอาราวแรก (4 เฟรม)
                rr = [(i * H // 4, (i + 1) * H // 4) for i in range(4)][:1]
                cc = [(i * W // 4, (i + 1) * W // 4) for i in range(4)]
            else:
                rr = grid_split(a.sum(1), rows)
                cc = grid_split(a.sum(0), cols)
        except ValueError as e:
            print(f"skip {name}: {e}")
            continue
        n = 0
        for ri, (y0, y1) in enumerate(rr):
            for ci, (x0, x1) in enumerate(cc):
                fr = to_frame(im[y0:y1, x0:x1], a[y0:y1, x0:x1])
                if fr is None:
                    raise SystemExit(f"{name}: เซลล์ r{ri}c{ci} ว่าง")
                Image.fromarray(fr).save(f"gen/base/{name}_r{ri}c{ci}.png")
                n += 1
        done.append(f"{name}={n}")
    print("sliced:", " ".join(done) or "nothing")


if __name__ == "__main__":
    main()
