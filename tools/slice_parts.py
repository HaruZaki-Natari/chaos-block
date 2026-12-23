#!/usr/bin/env python3
"""slice_parts.py — หั่นชีด "แยกร่าง" (exploded parts) เป็นชิ้นเดียวๆ ให้ Godot rig

ชีด = grid คงที่ (parts: 3×2, weapons: 3×1) — หั่นตามเขต cell แล้วครอป alpha-bbox
ต่อชิ้น (ทนกับตำแหน่งที่ model ขยับเล็กน้อย) → gen/parts/{name}.png

ใช้: python3 tools/slice_parts.py
"""
import numpy as np
from PIL import Image
from pathlib import Path

OUT = Path("gen/parts")
OUT.mkdir(parents=True, exist_ok=True)

# ลำดับตาม prompt (r1: head, torso, armA / r2: armB, legA, legB)
PARTS = [
    ("parts_m_side", "m_side", 3, 2, ["head", "torso", "arm_a", "arm_b", "leg_a", "leg_b"]),
    ("parts_m_front", "m_front", 3, 2, ["head", "torso", "arm_a", "arm_b", "leg_a", "leg_b"]),
    ("parts_f_side", "f_side", 3, 2, ["head", "torso", "arm_a", "arm_b", "leg_a", "leg_b"]),
    ("parts_f_front", "f_front", 3, 2, ["head", "torso", "arm_a", "arm_b", "leg_a", "leg_b"]),
    ("weapons_rig", "wep", 3, 1, ["bat", "machete", "pistol"]),
]

def _largest_cc(mask: np.ndarray) -> np.ndarray:
    """เก็บ connected component ใหญ่สุด (BFS บน boolean mask) — ตัดเส้นขอบ/ชิ้นปลอม"""
    h, w = mask.shape
    seen = np.zeros_like(mask, dtype=bool)
    best, best_size = None, 0
    from collections import deque
    for sy in range(h):
        for sx in range(w):
            if mask[sy, sx] and not seen[sy, sx]:
                q = deque([(sy, sx)])
                seen[sy, sx] = True
                comp = []
                while q:
                    y, x = q.popleft()
                    comp.append((y, x))
                    for ny, nx in ((y-1, x), (y+1, x), (y, x-1), (y, x+1)):
                        if 0 <= ny < h and 0 <= nx < w and mask[ny, nx] and not seen[ny, nx]:
                            seen[ny, nx] = True
                            q.append((ny, nx))
                if len(comp) > best_size:
                    best, best_size = comp, len(comp)
    out = np.zeros_like(mask, dtype=bool)
    if best:
        for y, x in best:
            out[y, x] = True
    return out


def _bg_mask(img: np.ndarray) -> np.ndarray:
    """mask ของพื้นหลังชมพู/ม่วง (model ไม่ได้ใช้สีตายตัว — บางใบไล่เฉด vignette)
    rule: R สูง, G ต่ำ, B กลาง-สูง, R > B (pink/magenta family)"""
    R, G, B = img[..., 0], img[..., 1], img[..., 2]
    # R >= B-20: รองรับ magenta บริสุทธิ์ (255,0,255) ที่ R==B ด้วย
    return (R > 150) & (G < 90) & (B > 95) & (R >= B - 20)


def slice_sheet(src: str, prefix: str, cols: int, rows: int, names: list) -> int:
    p = Path(src if src.endswith(".png") else src + ".png")
    if not p.exists():
        p = Path("gen") / p.name
    if not p.exists():
        print(f"  SKIP {src}")
        return 0
    img = np.asarray(Image.open(p).convert("RGB"), dtype=np.int32)
    H, W, _ = img.shape
    ink = ~_bg_mask(img)
    ok = 0
    cw, ch = W // cols, H // rows
    for r in range(rows):
        for c in range(cols):
            i = r * cols + c
            if i >= len(names):
                break
            # เขต cell + margin กันขอบ cell โดนชิ้น隔壁
            y0, y1 = r * ch, (r + 1) * ch
            x0, x1 = c * cw, (c + 1) * cw
            m = ink[y0:y1, x0:x1]
            ys, xs = np.where(m)
            if len(xs) < 40:
                print(f"  !! {prefix}_{names[i]}: cell ว่าง")
                continue
            # ครอป bbox แบบเผื่อ padding 2px
            pad = 2
            cy0, cy1 = max(0, ys.min() - pad), min(m.shape[0], ys.max() + 1 + pad)
            cx0, cx1 = max(0, xs.min() - pad), min(m.shape[1], xs.max() + 1 + pad)
            sub = img[y0 + cy0:y0 + cy1, x0 + cx0:x0 + cx1]
            sub_ink = ink[y0 + cy0:y0 + cy1, x0 + cx0:x0 + cx1]
            # เก็บเฉพาะ connected component ใหญ่สุด (ตัดเส้นขอบชมพูค้าง/ชิ้นส่วนเกิน)
            sub_ink = _largest_cc(sub_ink)
            ys2, xs2 = np.where(sub_ink)
            if len(xs2) >= 40:
                sub = sub[ys2.min():ys2.max() + 1, xs2.min():xs2.max() + 1]
                sub_ink = sub_ink[ys2.min():ys2.max() + 1, xs2.min():xs2.max() + 1]
            rgba = np.dstack([np.clip(sub, 0, 255).astype(np.uint8), (sub_ink * 255).astype(np.uint8)])
            out = OUT / f"{prefix}_{names[i]}.png"
            Image.fromarray(rgba).save(out)
            ok += 1
    return ok


def main() -> None:
    total = 0
    for src, prefix, cols, rows, names in PARTS:
        n = slice_sheet(src, prefix, cols, rows, names)
        print(f"  {prefix}: {n}/{len(names)} ชิ้น")
        total += n
    # รายงานขนาด
    for f in sorted(OUT.glob("*.png")):
        im = Image.open(f)
        print(f"    {f.name}: {im.size}")
    print(f"total {total} pieces -> {OUT}")


if __name__ == "__main__":
    main()
