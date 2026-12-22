#!/usr/bin/env python3
"""ตัดตัวละครจาก reference sheets → atlas PNG + src/sprite_data.rs (generated).

Sources:
  reference/character/02-animation-sheet-v01.jpg  -> interact/pickup (4F, male+female)
  reference/character/03-8dir-sheet-v01.jpg      -> walk 4 ทิศ x4F + attack 3F (male+female)

Grids วัดจากภาพจริง ( calibrated ด้วย detector + banner view ):
  02: rows y=[82,183,296,414,521,629], cols x=377+round(100.4k), cell 94x90
  03: walk rows y=[112,185,258,331]/[434,507,581,656], cols x=[603,672,741,810], cell 63x66
      attack rows y=331/656, cols x=[1075,1155,1235], cell 72x66

Output:
  assets/characters.png   (1288 x 1792 RGBA: 28 rows x 23 frames, 56x64/frame)
  src/sprite_data.rs      (const tables ให้ Rust ใช้ — ห้ามแก้มือ)
"""
import os
import sys
from collections import Counter, deque

import numpy as np
from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ANIM = os.path.join(ROOT, "reference/character/02-animation-sheet-v01.jpg")
DIRS = os.path.join(ROOT, "reference/character/03-8dir-sheet-v01.jpg")
OUT_PNG = os.path.join(ROOT, "assets/characters.png")
OUT_RS = os.path.join(ROOT, "src/sprite_data.rs")

FW, FH = 56, 64              # frame canvas (feet bottom-center)
INSET = 5                    # ตัดขอบกรอบขาวออก
VARIANTS = 14                # = SWATCHES.len() (data.rs)
GENDERS = ["M", "F"]

# ---------------------------------------------------------------- grid tables
ANIM_ROWS = {"M_pick": 296, "F_pick": 629}          # pickup rows (only pick used from 02)
ANIM_X = [377 + round(100.4 * k) for k in range(6)]  # 377,477,578,678,779,879
ANIM_CW, ANIM_CH = 94, 90

WALK_ROWS = {"M": [112, 185, 258, 331], "F": [434, 507, 581, 656]}  # N,S,EW,DIAG
WALK_X = [603, 672, 741, 810]
WALK_CW, WALK_CH = 63, 66
ATK_ROW = {"M": 331, "F": 656}
ATK_X = [1070, 1139, 1208]      # วัดจาก non-bg col runs (content จริง 1079/1140/1212)
ATK_CW, ATK_CH = 66, 66
ANIM_PICK_CH = 84               #  cropสั้นลง กัน label F1/F2 ใต้เซลล์หลุดเข้ามา

# frame order in each row (23 frames)
# 0-3 walk N, 4-7 walk S, 8-11 walk E, 12-15 walk SE, 16-18 attack, 19-22 pick
ROW_LEN = 39
F_WALK_N, F_WALK_S, F_WALK_E, F_WALK_SE, F_ATK, F_PICK = 0, 4, 8, 12, 16, 19
# punch: 4 ทิศ (N,S,E,SE) x 4 เฟรม — ตรงกลาง/ขวาล่างของแถว (ท่าต่อยโดยเฉพาะ)
F_PUNCH_N, F_PUNCH_S, F_PUNCH_E, F_PUNCH_SE = 23, 27, 31, 35


def is_bg(px: np.ndarray) -> np.ndarray:
    """blueprint พื้นหลัง = น้ำเงินเข้ม/เส้นกริดฟ้า — sprite outline (ดำ) จะเป็นกำแพงกัน flood"""
    r = px[..., 0].astype(int)
    g = px[..., 1].astype(int)
    b = px[..., 2].astype(int)
    mean = (r + g + b) // 3
    return (b > r + 12) & (b > 45) & (mean < 135)


def cut(cell: np.ndarray, strip_shadow: bool = False) -> np.ndarray | None:
    """flood-fill ลอก bg ออก เหลือ sprite (RGBA)"""
    h, w, _ = cell.shape
    bg = is_bg(cell)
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
    if strip_shadow:
        # เงา ellipticalใต้เท้า (สี neutral ดำ กว้างผิดปกติ) = แถวล่างกว้างกว่าตัวมาก
        for _ in range(20):
            rows = np.nonzero(alpha.any(axis=1))[0]
            if len(rows) < 20:
                break
            lo = rows[-1]
            w_b = int(alpha[lo].sum())
            ref_rows = alpha[max(0, lo - 14): max(1, lo - 3)]
            ref = float(np.median((ref_rows > 0).sum(axis=1))) if ref_rows.size else 0.0
            if w_b > 20 and ref > 0 and w_b > ref * 1.75:
                alpha[lo, :] = 0
                rgba[lo, :, 3] = 0
            else:
                break
    # trim เฉพาะพิกเซลที่มี alpha
    ys, xs = np.nonzero(alpha)
    if len(ys) == 0:
        return None
    return rgba[ys.min():ys.max() + 1, xs.min():xs.max() + 1]



def skin_color(frame: np.ndarray) -> tuple:
    """สีผิวจากช่วงหัว (warm pixels)"""
    a = frame[..., 3]
    ys, xs = np.nonzero(a)
    if len(ys) == 0:
        return (235, 195, 155)
    top = ys.min()
    band = frame[top: top + max(6, (ys.max() - top) // 4)]
    m = band[..., 3] > 0
    px = band[m]
    cnt = Counter()
    for r, g, b in px[:, :3]:
        r, g, b = int(r), int(g), int(b)
        if r > 150 and r > b + 25 and g > 90:
            cnt[(r, g, b)] += 1
    return cnt.most_common(1)[0][0] if cnt else (235, 195, 155)


def _line(px: np.ndarray, a, b, th: int, color) -> None:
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


def punch_frame(body: np.ndarray, dv: tuple, phase: int, shirt: tuple, skin: tuple) -> np.ndarray:
    """เพิ่มแขนต่อยลงบนเฟรมยืน — phase: 0 windup, 1 jab, 2 impact, 3 recover"""
    img = body.copy()
    h, w, _ = img.shape
    ys, xs = np.nonzero(img[..., 3])
    top, bot = ys.min(), ys.max()
    cx = (xs.min() + xs.max()) // 2
    sy = top + int((bot - top) * 0.32)          # ระดับไหล่
    dx, dy = dv
    px_, py_ = -dy, dx                           # ตั้งฉาก
    reach = [6, 14, 16, 9][phase]
    back = 3 if phase == 0 else 0
    sh = (cx + px_ * 4 - dx * back, sy - dy * back)
    fist = (sh[0] + dx * reach + px_, sh[1] + dy * reach + py_)
    dark = (21, 18, 26)
    # outline แล้วค่อยสี (ลำตัวสีเสื้อก่อน ปลายเป็นผิว + กำปั้น)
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


def place(canvas: np.ndarray, img: np.ndarray, row: int, col: int) -> None:
    """วาง sprite ให้ feet ชิดล่าง กึ่งกลางแนวนอน"""
    h, w, _ = img.shape
    scale = min(FW / w, (FH - 4) / h, 1.0)
    if scale < 1.0:
        nw, nh = max(1, int(w * scale)), max(1, int(h * scale))
        img = np.asarray(Image.fromarray(img).resize((nw, nh), Image.NEAREST))
        h, w, _ = img.shape
    x0 = col * FW + (FW - w) // 2
    y0 = row * FH + (FH - 4 - h)
    canvas[y0:y0 + h, x0:x0 + w] = img


def grab(img: np.ndarray, x: int, y: int, cw: int, ch: int, strip: bool = True) -> np.ndarray | None:
    cell = img[y + INSET:y + ch - INSET, x + INSET:x + cw - INSET]
    if cell.shape[0] < 8 or cell.shape[1] < 8:
        return None
    return cut(cell, strip_shadow=strip)


def shirt_color(frame: np.ndarray) -> tuple:
    """สีเสื้อฐาน = บ่อยสุดในช่วง torso ที่ไม่ใช่เงา/ผิว/ผม"""
    a = frame[..., 3]
    ys, xs = np.nonzero(a)
    if len(ys) == 0:
        return (120, 130, 130)
    top, bot = ys.min(), ys.max()
    left, right = xs.min(), xs.max()
    band = frame[top + int((bot - top) * 0.34): top + int((bot - top) * 0.50),
                 left:right]
    mask = band[..., 3] > 0
    px = band[mask]
    cnt = Counter()
    for r, g, b in px[:, :3]:
        r, g, b = int(r), int(g), int(b)
        mean = (r + g + b) // 3
        # เฉพาะสีเสื้อ: ไม่ใช่ผิว(warm) ไม่ดำ ไม่ขาวจ้า
        if 55 < mean < 210 and not (r > b + 20 and r > g + 10) and (g >= r - 5 or b >= r - 5):
            cnt[(r, g, b)] += 1
    if not cnt:
        return (120, 130, 130)
    c = cnt.most_common(1)[0][0] if cnt else (120, 130, 130)
    if sum(c) / 3 < 90:
        c = (109, 119, 120)   # band ดันไปติดผม/เงา → ค่าเสื้อจริงของชีตฝั่งหญิง
    return c


def retint(frame: np.ndarray, base: tuple, target_rgb: tuple) -> np.ndarray:
    """เปลี่ยนสีเสื้อแบบรักษาแสงเงา (luminance-preserving)"""
    out = frame.copy()
    r = frame[..., 0].astype(int); g = frame[..., 1].astype(int); b = frame[..., 2].astype(int)
    d = np.sqrt((r - base[0]) ** 2 + (g - base[1]) ** 2 + (b - base[2]) ** 2)
    sel = (d < 75) & (frame[..., 3] > 0)
    lum_base = max(1, (base[0] * 3 + base[1] * 6 + base[2]) // 10)
    tr, tg, tb = target_rgb
    for chan, tv in ((0, tr), (1, tg), (2, tb)):
        src = frame[..., chan].astype(int)
        lum = (src * 3 + frame[..., 1].astype(int) * 6 + frame[..., 2].astype(int)) // 10
        newv = np.clip(tv * lum // max(1, lum_base), 0, 255)
        ch = out[..., chan]
        ch[sel] = newv[sel].astype(np.uint8)
    return out


def main() -> int:
    src_anim = np.asarray(Image.open(ANIM).convert("RGB"))
    src_dir = np.asarray(Image.open(DIRS).convert("RGB"))

    # ---- ตัดเฟรมต้นฉบับ (ยังไม่ tint) ------------------------------------
    base: dict[str, list[np.ndarray]] = {g: [None] * F_PUNCH_N for g in GENDERS}  # type: ignore (23 เดิม + ชก16 ต่อท้าย)
    for gi, g in enumerate(GENDERS):
        # walk N,S,E,SE จาก 03
        for di, row_y in enumerate(WALK_ROWS[g]):
            for k in range(4):
                f = grab(src_dir, WALK_X[k], row_y, WALK_CW, WALK_CH)
                if f is None:
                    print(f"FAIL walk {g} d{di} f{k}"); return 1
                base[g][F_WALK_N + di * 4 + k] = f
        # attack 3F
        for k in range(3):
            f = grab(src_dir, ATK_X[k], ATK_ROW[g], ATK_CW, ATK_CH)
            if f is None:
                print(f"FAIL atk {g} f{k}"); return 1
            base[g][F_ATK + k] = f
        # pick 4F จาก 02 (แถว M_pick/F_pick, 4 คอลัมน์แรก) — strip เงาใต้เท้า
        row_y = ANIM_ROWS[f"{g}_pick"]
        for k in range(4):
            f = grab(src_anim, ANIM_X[k], row_y, ANIM_CW, ANIM_PICK_CH, strip=True)
            if f is None:
                print(f"FAIL pick {g} f{k}"); return 1
            base[g][F_PICK + k] = f

    # ---- ท่าชก (fists = ต่อยจริง ไม่ใช่ท่าไม้ตี) 4 ทิศ x 4 เฟรม -------------
    PUNCH_DIRS = [(0, -1), (0, 1), (1, 0), (1, 1)]   # N, S, E, SE
    for g in GENDERS:
        shirt = shirt_color(base[g][F_WALK_S])
        skin = skin_color(base[g][F_WALK_S])
        for di, dv in enumerate(PUNCH_DIRS):
            body0 = base[g][F_WALK_N + di * 4]        # เฟรมยืนของทิศนั้น
            for ph in range(4):
                base[g].append(punch_frame(body0, dv, ph, shirt, skin))
    assert all(len(base[g]) == ROW_LEN for g in GENDERS)

    # ---- ตรวจ + รายงานขนาด ------------------------------------------------
    for g in GENDERS:
        for i, f in enumerate(base[g]):
            h, w, _ = f.shape
            if not (12 <= w <= 60 and 16 <= h <= 62):
                print(f"WARN {g} frame{i} size {w}x{h}")
    sample = base["M"][F_WALK_S + 1]
    sb = shirt_color(sample)
    sf = shirt_color(base["F"][F_WALK_S + 1])
    print(f"shirt base M={sb} F={sf}")

    # ---- สร้าง atlas: row = gender*14 + variant --------------------------
    rows_total = len(GENDERS) * VARIANTS
    atlas = np.zeros((rows_total * FH, ROW_LEN * FW, 4), dtype=np.uint8)

    SW = [(0xf2, 0xf2, 0xf2), (0x1c, 0x1c, 0x22), (0x6b, 0x42, 0x26), (0xb8, 0x32, 0x32),
          (0xe8, 0x84, 0x2c), (0xd9, 0xbd, 0x3c), (0x5a, 0x8f, 0x3c), (0x3c, 0x8f, 0xc0),
          (0x2f, 0x4f, 0x7a), (0x6a, 0x3f, 0x8f), (0xc4, 0x5a, 0x9e), (0xb0, 0x7a, 0x55),
          (0xe3, 0xc2, 0x9f), (0x6e, 0x6e, 0x74)]

    for gi, g in enumerate(GENDERS):
        base_shirt = sb if g == "M" else sf
        for v, sw in enumerate(SW):
            row = gi * VARIANTS + v
            for i, f in enumerate(base[g]):
                place(atlas, retint(f, base_shirt, sw), row, i)

    os.makedirs(os.path.dirname(OUT_PNG), exist_ok=True)
    Image.fromarray(atlas, "RGBA").save(OUT_PNG)
    print(f"wrote {OUT_PNG}  {atlas.shape[1]}x{atlas.shape[0]}  "
          f"({os.path.getsize(OUT_PNG)} bytes)")

    # ---- สร้าง Rust data -------------------------------------------------
    rs = f"""// AUTO-GENERATED โดย tools/make_characters.py — ห้ามแก้มือ.
// Atlas: assets/characters.png ({atlas.shape[1]}x{atlas.shape[0]}), frame {FW}x{FH},
// 28 rows (= 2 เพศ x 14 สีเสื้อ/ SWATCHES), 23 frames/row.
// order: 0-3 walk N | 4-7 walk S | 8-11 walk E | 12-15 walk SE | 16-18 attack | 19-22 pick

pub const CHAR_FW: u16 = {FW};
pub const CHAR_FH: u16 = {FH};
pub const CHAR_ATLAS_W: u16 = {atlas.shape[1]};
pub const CHAR_ATLAS_H: u16 = {atlas.shape[0]};
pub const CHAR_VARIANTS: usize = {VARIANTS};
pub const CHAR_ROW_LEN: usize = {ROW_LEN};

pub const F_WALK_N: usize = {F_WALK_N};
pub const F_WALK_S: usize = {F_WALK_S};
pub const F_WALK_E: usize = {F_WALK_E};
pub const F_WALK_SE: usize = {F_WALK_SE};
pub const F_ATK: usize = {F_ATK};
pub const F_PICK: usize = {F_PICK};
pub const F_PUNCH_N: usize = {F_PUNCH_N};
pub const F_PUNCH_S: usize = {F_PUNCH_S};
pub const F_PUNCH_E: usize = {F_PUNCH_E};
pub const F_PUNCH_SE: usize = {F_PUNCH_SE};

/// พิกเซลบน atlas ของ (gender0=M,1=F) + variant สีเสื้อ + ลำดับเฟรมในแถว
pub fn char_cell(gender: usize, variant: usize, frame: usize) -> (u16, u16) {{
    let row = (gender.min(1) * CHAR_VARIANTS + variant.min(CHAR_VARIANTS - 1)) as u16;
    ((frame.min(CHAR_ROW_LEN - 1) as u16) * CHAR_FW, row * CHAR_FH)
}}
"""
    with open(OUT_RS, "w") as fh:
        fh.write(rs)
    print(f"wrote {OUT_RS}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
