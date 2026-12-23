#!/usr/bin/env python3
"""slice_walk2.py — หั่น walk sheet "2 คอลัมน์ท่าตรงข้าม A/B × 4 แถว" → {name}_r{r}c{c}.png

ใช้ argmax pair เลือกคอลัมน์ที่ต่างกันสุด (ทน model วาดคอลัมน์เกิน/น้อยเกิน)
ไม่ใช้ connected-component กับ walk (ขา = คนละ comp แต่เป็นส่วนหนึ่งของท่า)

ใช้: python3 tools/slice_walk2.py name1 name2 ...   (src = gen/{name}.png → gen/base/)
"""
import sys
import itertools
from pathlib import Path

import numpy as np
from PIL import Image

sys.path.insert(0, "tools")
from slice_parts import _bg_mask


def _runs(mask_1d: np.ndarray, min_w: int = 10, gap: int = 3) -> list:
    idx = np.where(mask_1d)[0]
    if len(idx) == 0:
        return []
    out = []
    start = prev = idx[0]
    for x in idx[1:]:
        if x - prev > gap:
            out.append((start, prev))
            start = x
        prev = x
    out.append((start, prev))
    return [r for r in out if r[1] - r[0] >= min_w]


def _best_pair(ink: np.ndarray, cols: list):
    masks = [ink[:, x0:x1 + 1] for x0, x1 in cols]
    hh = max(m.shape[0] for m in masks)
    ww = max(m.shape[1] for m in masks)

    def pad(m):
        o = np.zeros((hh, ww), bool)
        o[:m.shape[0], :m.shape[1]] = m
        return o

    pm = [pad(m) for m in masks]
    best = None
    for i, j in itertools.combinations(range(len(pm)), 2):
        a, b = pm[i], pm[j]
        if a.sum() < 300 or b.sum() < 300 or (a & b).sum() < 50:
            continue
        d = (a ^ b).sum() / (a | b).sum()
        if best is None or d > best[2]:
            best = (i, j, d)
    return best


def slice_walk(src: str, name: str, outdir: str = "gen/base") -> bool:
    p = Path(src if src.endswith(".png") else src + ".png")
    if not p.exists():
        p = Path("gen") / p.name
    if not p.exists():
        print(f"  SKIP {src}")
        return False
    img = np.asarray(Image.open(p).convert("RGB"), dtype=np.int32)
    ink = ~_bg_mask(img)
    cols = _runs(ink.any(axis=0))
    rows = _runs(ink.any(axis=1))
    if len(rows) != 4 or len(cols) < 2:
        print(f"  {name}: layout cols={len(cols)} rows={len(rows)} — SKIP")
        return False
    pair = _best_pair(ink, cols)
    if pair is None:
        print(f"  {name}: no viable pair")
        return False
    i, j, d = pair
    out = Path(outdir)
    for f in out.glob(f"{name}_r*c*.png"):
        f.unlink()
    for r, (y0, y1) in enumerate(rows):
        for ci, (x0, x1) in enumerate((cols[i], cols[j])):
            sub = img[y0:y1 + 1, x0:x1 + 1]
            m = ink[y0:y1 + 1, x0:x1 + 1]
            ys, xs = np.where(m)
            if len(xs) < 40:
                print(f"  {name}: r{r}c{ci} empty")
                continue
            pad = 2
            cy0, cy1 = max(0, ys.min() - pad), min(m.shape[0], ys.max() + 1 + pad)
            cx0, cx1 = max(0, xs.min() - pad), min(m.shape[1], xs.max() + 1 + pad)
            sub2 = sub[cy0:cy1, cx0:cx1]
            m2 = m[cy0:cy1, cx0:cx1]
            rgba = np.dstack([
                np.clip(sub2, 0, 255).astype(np.uint8),
                (m2 * 255).astype(np.uint8),
            ])
            Image.fromarray(rgba).save(out / f"{name}_r{r}c{ci}.png")
    print(f"  {name}: {len(cols)}cols pick({i},{j}) diff={d * 100:.0f}%")
    return True


def main() -> None:
    names = sys.argv[1:]
    if not names:
        print("usage: slice_walk2.py <name> ...")
        return
    ok = 0
    for n in names:
        if slice_walk(f"gen/{n}.png", n):
            ok += 1
    print(f"{ok}/{len(names)} sheets sliced")


if __name__ == "__main__":
    main()
