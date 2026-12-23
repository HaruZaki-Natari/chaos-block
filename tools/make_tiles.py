#!/usr/bin/env python3
"""สร้าง tileset 32x32 ตามเขตเมือง9 สไตล์ + พื้นชนิดต่าง ๆ → assets/tiles.png + src/tiles_data.rs

Layout (index):
  0 grass1  1 grass2  2 road  3 sidewalk  4 concrete  5 sand  6 floor_wood  7 floor_tile
  8 fence  9 rubble
  10 + d*3 + {0 wall, 1 window, 2 door}  (d = District 0..8: Wilds..Docks)
"""
import os
import sys

import numpy as np
from PIL import Image, ImageDraw

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT_PNG = os.path.join(ROOT, "assets/tiles.png")
OUT_RS = os.path.join(ROOT, "src/tiles_data.rs")
T = 32
COLS = 8

rng = np.random.RandomState(7)


def new_tile(bg=(0, 0, 0, 0)):
    return Image.new("RGBA", (T, T), bg)


def noise(img, colors, n, seed):
    r = np.random.RandomState(seed)
    d = ImageDraw.Draw(img)
    for _ in range(n):
        x, y = r.randint(0, T), r.randint(0, T)
        c = colors[r.randint(0, len(colors))]
        d.rectangle([x, y, x + 1, y + 1], fill=c)


# ------------------------------------------------------------------ ground
def grass(v):
    img = new_tile((90, 154, 70, 255))
    noise(img, [(74, 134, 58, 255), (106, 170, 84, 255), (66, 122, 52, 255)], 60, 10 + v)
    d = ImageDraw.Draw(img)
    r = np.random.RandomState(20 + v)
    for _ in range(12):                      # ใบหญ้า (หนาขึ้น v0.5)
        x, y = r.randint(1, T - 2), r.randint(4, T - 1)
        d.line([(x, y), (x, y - 3)], fill=(58, 110, 46, 255))
        if r.rand() < 0.4:
            d.line([(x + 1, y), (x + 2, y - 2)], fill=(70, 126, 54, 255))
    if v == 1:
        for _ in range(3):                   # ดอกหญ้า
            x, y = r.randint(2, T - 3), r.randint(2, T - 3)
            d.rectangle([x, y, x + 1, y + 1], fill=(240, 230, 140, 255))
    return img


def road(_):
    img = new_tile((60, 64, 74, 255))
    noise(img, [(52, 56, 66, 255), (70, 74, 84, 255), (46, 50, 58, 255)], 70, 30)
    d = ImageDraw.Draw(img)
    r = np.random.RandomState(31)
    if r.rand() < 0.5:                       # รอยร้าว
        x = r.randint(4, T - 8)
        d.line([(x, 4), (x + 4, 14), (x + 2, 26)], fill=(44, 47, 55, 255))
    if r.rand() < 0.35:                      # ฝาท่อ (v0.5)
        cx, cy = r.randint(8, T - 8), r.randint(8, T - 8)
        d.ellipse([cx - 4, cy - 4, cx + 4, cy + 4], fill=(52, 55, 63, 255),
                  outline=(74, 78, 88, 255))
    return img


def sidewalk(_):
    img = new_tile((168, 164, 154, 255))
    noise(img, [(156, 152, 142, 255), (178, 174, 164, 255)], 40, 40)
    d = ImageDraw.Draw(img)
    d.line([(0, 0), (T, 0)], fill=(198, 194, 184, 255))             # bevel บน (v0.5)
    d.line([(0, 15), (T, 15)], fill=(136, 132, 124, 255))
    d.line([(15, 0), (15, T)], fill=(136, 132, 124, 255))
    d.line([(0, 16), (T, 16)], fill=(184, 180, 170, 255))
    r = np.random.RandomState(41)
    if r.rand() < 0.6:
        x = r.randint(3, T - 6)
        d.line([(x, 3), (x + 3, 12), (x + 1, 22)], fill=(146, 142, 132, 255))
    return img


def concrete(_):
    img = new_tile((138, 138, 136, 255))
    noise(img, [(126, 126, 124, 255), (150, 150, 148, 255), (118, 118, 116, 255)], 70, 50)
    d = ImageDraw.Draw(img)
    d.ellipse([4, 18, 20, 30], fill=(128, 126, 120, 255))
    return img


def sand(_):
    img = new_tile((184, 154, 106, 255))
    noise(img, [(172, 142, 96, 255), (196, 166, 118, 255)], 60, 60)
    return img


def floor_wood(_):
    img = new_tile((168, 124, 82, 255))
    d = ImageDraw.Draw(img)
    for i, y in enumerate(range(0, T, 8)):
        d.line([(0, y), (T, y)], fill=(134, 94, 60, 255))
        d.line([(0, y + 1), (T, y + 1)], fill=(182, 138, 96, 255))
        xo = (i * 11) % 24
        d.line([(xo, y), (xo, y + 8)], fill=(134, 94, 60, 255))
    noise(img, [(150, 110, 72, 255)], 26, 70)
    return img


def floor_tile(_):
    img = new_tile((184, 176, 160, 255))
    d = ImageDraw.Draw(img)
    for y in range(0, T, 16):
        for x in range(0, T, 16):
            if (x // 16 + y // 16) % 2 == 0:
                d.rectangle([x, y, x + 15, y + 15], fill=(152, 144, 128, 255))
    d.line([(0, 16), (T, 16)], fill=(130, 124, 110, 255))
    d.line([(16, 0), (16, T)], fill=(130, 124, 110, 255))
    return img


def fence(_):
    img = new_tile((138, 138, 136, 255))   # ทึบ (รั้ว standalone ไม่มีพื้นหลัง)
    d = ImageDraw.Draw(img)
    for y in (6, 15, 24):
        d.rectangle([0, y, T, y + 3], fill=(96, 100, 108, 255), outline=(60, 62, 70, 255))
    for x in (2, 15, 28):
        d.rectangle([x, 2, x + 2, 30], fill=(78, 82, 90, 255))
    return img


def rubble(_):
    img = new_tile((106, 98, 90, 255))
    noise(img, [(122, 114, 104, 255), (88, 82, 76, 255), (140, 132, 120, 255)], 80, 80)
    d = ImageDraw.Draw(img)
    r = np.random.RandomState(81)
    for _ in range(4):
        x, y = r.randint(1, T - 7), r.randint(1, T - 6)
        w, h = r.randint(4, 8), r.randint(3, 6)
        d.rectangle([x, y, x + w, y + h], fill=(150, 144, 134, 255), outline=(70, 66, 60, 255))
    return img


# ---------------------------------------------------------------- walls
def wall_base(d):
    """พื้นผิวผนังตามเขต (ค่า wall_color จาก world.rs เป็นตัวกำหนดโทน)"""
    img = new_tile((255, 255, 255, 255))
    dr = ImageDraw.Draw(img)
    if d == 0:      # Wilds — ท่อนซุงแนวนอน
        for y in range(0, T, 7):
            dr.rectangle([0, y, T, y + 6], fill=(140, 104, 66, 255), outline=(96, 68, 42, 255))
            dr.line([(0, y + 1), (T, y + 1)], fill=(160, 120, 78, 255))
    elif d == 1:    # Park — อิฐแดง
        for y in range(0, T, 8):
            off = 0 if (y // 8) % 2 == 0 else 8
            for x in range(-8, T, 16):
                dr.rectangle([x + off, y, x + off + 14, y + 6], fill=(176, 106, 82, 255),
                             outline=(140, 80, 60, 255))
    elif d == 2:    # Military — คอนกรีต + อำพัน
        dr.rectangle([0, 0, T, T], fill=(111, 122, 95, 255))
        noise(img, [(96, 106, 82, 255), (124, 134, 108, 255)], 50, 90)
        dr.ellipse([2, 14, 14, 26], fill=(98, 108, 84, 255))
        dr.ellipse([18, 4, 30, 14], fill=(120, 130, 104, 255))
    elif d == 3:    # Rich — ครีม stucco
        dr.rectangle([0, 0, T, T], fill=(232, 216, 184, 255))
        noise(img, [(224, 208, 176, 255), (240, 226, 196, 255)], 40, 91)
        dr.rectangle([0, 27, T, T], fill=(206, 188, 156, 255))
        dr.line([(0, 26), (T, 26)], fill=(188, 168, 134, 255))
    elif d == 4:    # Downtown — กระจก + เหล็ก
        dr.rectangle([0, 0, T, T], fill=(58, 90, 122, 255))
        dr.line([(10, 0), (10, T)], fill=(122, 144, 168, 255))
        dr.line([(21, 0), (21, T)], fill=(122, 144, 168, 255))
        dr.line([(0, 10), (T, 10)], fill=(110, 132, 156, 255))
        dr.line([(0, 21), (T, 21)], fill=(110, 132, 156, 255))
        dr.line([(2, 18), (12, 6)], fill=(110, 150, 186, 255))    # สะท้อนแสง
        dr.line([(14, 30), (28, 14)], fill=(100, 140, 178, 255))
    elif d == 5:    # Suburbs — ไม้_sidng สีทราย
        for y in range(0, T, 5):
            dr.rectangle([0, y, T, y + 4], fill=(207, 168, 120, 255))
            dr.line([(0, y + 4), (T, y + 4)], fill=(176, 138, 94, 255))
    elif d == 6:    # Industrial — ลูกฟูก + สนิม
        for x in range(0, T, 4):
            dr.rectangle([x, 0, x + 2, T], fill=(128, 122, 116, 255))
            dr.rectangle([x + 2, 0, x + 3, T], fill=(104, 98, 94, 255))
        dr.rectangle([20, 4, 30, 18], fill=(150, 104, 66, 255))    # สนิม
        dr.rectangle([2, 22, 9, 30], fill=(146, 100, 62, 255))
    elif d == 7:    # Slums — แผ่นไม้หลากสี
        cols = [(122, 92, 62, 255), (98, 76, 54, 255), (140, 110, 74, 255), (88, 70, 52, 255)]
        for i, x in enumerate(range(0, T, 7)):
            dr.rectangle([x, 0, x + 6, T], fill=cols[i % 4])
            dr.line([(x, 0), (x, T)], fill=(66, 52, 40, 255))
        dr.rectangle([16, 12, 28, 24], fill=(110, 114, 120, 255), outline=(70, 72, 78, 255))  # แผ่นซ่อม
    else:           # Docks — ตู้คอนเทนเนอร์
        dr.rectangle([0, 0, T, T], fill=(79, 116, 128, 255))
        for x in range(0, T, 5):
            dr.rectangle([x, 0, x + 2, T], fill=(66, 98, 108, 255))
            dr.rectangle([x + 3, 0, x + 4, T], fill=(92, 130, 142, 255))
        for y in (3, 28):
            for x in range(2, T, 6):
                dr.point((x, y), fill=(50, 74, 82, 255))            # หมุด
    return img


def wall_tile(d):
    img = wall_base(d)
    dr = ImageDraw.Draw(img)
    dr.rectangle([0, 0, T, 3], fill=(255, 255, 255, 60))           # ขอบบนสว่าง
    dr.rectangle([0, 0, T, 1], fill=(255, 255, 255, 95))           # ขอบสว่างบน (v0.5)
    dr.rectangle([0, T - 4, T, T], fill=(0, 0, 0, 60))             # เงาฐาน (contact shadow)
    dr.rectangle([0, 0, T - 1, T - 1], outline=(30, 26, 34, 180))  # outline บาง
    return img


def window_tile(d):
    img = wall_base(d)
    dr = ImageDraw.Draw(img)
    frame = (40, 44, 54, 255) if d == 4 else (222, 218, 208, 255)
    dr.rectangle([5, 5, 26, 24], fill=frame, outline=(24, 22, 30, 255))
    dr.rectangle([7, 7, 24, 22], fill=(143, 208, 240, 255))
    dr.line([(8, 20), (18, 8)], fill=(200, 232, 248, 255))         # สะท้อน
    dr.line([(14, 22), (23, 12)], fill=(186, 224, 244, 255))
    dr.line([(15, 7), (15, 22)], fill=frame)                        # กากบาท
    dr.line([(7, 14), (24, 14)], fill=frame)
    dr.rectangle([5, 5, 26, 24], outline=(24, 22, 30, 255))
    dr.rectangle([4, 25, 28, 28], fill=(196, 192, 182, 255),        # ขอบหน้าต่าง (v0.5)
                 outline=(60, 56, 50, 255))
    dr.rectangle([0, 0, T - 1, T - 1], outline=(30, 26, 34, 180))
    return img


def door_tile(d):
    img = wall_base(d)
    dr = ImageDraw.Draw(img)
    if d in (4, 8, 6):      # ประตูเหล็ก
        dc, dc2 = (80, 88, 98, 255), (64, 70, 80, 255)
    else:
        dc, dc2 = (106, 68, 40, 255), (86, 54, 32, 255)
    dr.rectangle([7, 4, 24, 31], fill=dc, outline=(24, 22, 30, 255))
    dr.rectangle([9, 6, 22, 15], fill=dc2)
    dr.rectangle([9, 18, 22, 29], fill=dc2)
    dr.rectangle([20, 17, 22, 19], fill=(240, 200, 80, 255))        # ลูกบิด
    dr.rectangle([6, 29, 26, 31], fill=(150, 146, 138, 255),        # ธรณีประตู (v0.5)
                 outline=(70, 66, 60, 255))
    dr.rectangle([0, 0, T - 1, T - 1], outline=(30, 26, 34, 180))
    return img


def main():
    tiles = []
    tiles += [grass(0), grass(1), road(0), sidewalk(0), concrete(0), sand(0),
              floor_wood(0), floor_tile(0), fence(0), rubble(0)]
    for d in range(9):
        tiles += [wall_tile(d), window_tile(d), door_tile(d)]
    rows = (len(tiles) + COLS - 1) // COLS
    atlas = Image.new("RGBA", (COLS * T, rows * T), (0, 0, 0, 0))
    for i, im in enumerate(tiles):
        atlas.paste(im, ((i % COLS) * T, (i // COLS) * T))
    os.makedirs(os.path.dirname(OUT_PNG), exist_ok=True)
    atlas.save(OUT_PNG)
    print(f"wrote {OUT_PNG} {atlas.size} ({os.path.getsize(OUT_PNG)} bytes), {len(tiles)} tiles")

    rs = f"""// AUTO-GENERATED โดย tools/make_tiles.py — ห้ามแก้มือ.
// Atlas: assets/tiles.png ({atlas.size[0]}x{atlas.size[1]}), เซลล์ 32x32, {len(tiles)} ใบ

pub const TILE_ATLAS_W: u16 = {atlas.size[0]};
pub const TILE_ATLAS_H: u16 = {atlas.size[1]};
pub const TILE_CELL: u16 = 32;
pub const TILE_COUNT: usize = {len(tiles)};

pub const T_GRASS: usize = 0;
pub const T_GRASS2: usize = 1;
pub const T_ROAD: usize = 2;
pub const T_SIDEWALK: usize = 3;
pub const T_CONCRETE: usize = 4;
pub const T_SAND: usize = 5;
pub const T_FLOOR_WOOD: usize = 6;
pub const T_FLOOR_TILE: usize = 7;
pub const T_FENCE: usize = 8;
pub const T_RUBBLE: usize = 9;
/// ผนัง/หน้าต่าง/ประตู เริ่มที่ index นี้ (เขต d: wall = +d*3, window = +d*3+1, door = +d*3+2)
pub const T_WALL0: usize = 10;

pub fn tile_cell(i: usize) -> (u16, u16) {{
    let i = i.min(TILE_COUNT - 1);
    (((i % 8) as u16) * TILE_CELL, ((i / 8) as u16) * TILE_CELL)
}}
"""
    with open(OUT_RS, "w") as fh:
        fh.write(rs)
    print(f"wrote {OUT_RS}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
