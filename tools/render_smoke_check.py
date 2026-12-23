#!/usr/bin/env python3
"""render_smoke_check.py — ตรวจ screenshot จาก emulator (v1.0.1+)

exit 0 = PASS (เกมอยู่หน้าจอ + ภาพมีรายละเอียด)
exit 1 = fatal (เกมไม่ได้อยู่ foreground / screenshot พัง) — ไม่ต้อง retry
exit 2 = ภาพยังว่าง/uniform — retry ได้ (อาจยังโหลด)
ใช้: python3 tools/render_smoke_check.py smoke/godot.png
"""
import subprocess
import sys

from PIL import Image, ImageStat

if len(sys.argv) < 2:
    print("usage: render_smoke_check.py <png>")
    sys.exit(1)

out = subprocess.run(
    ["adb", "shell", "dumpsys", "window"], capture_output=True, text=True
).stdout
if "com.haruzaki.chaosblock" not in out:
    # retryable: game อาจยังโหลดช้าบน swiftshader — shell script จะเก็บ diagnostics ด้วย
    print("game not in foreground (yet) — retrying")
    sys.exit(2)

try:
    im = Image.open(sys.argv[1]).convert("RGB")
except Exception as e:  # noqa: BLE001
    print(f"::error::render-smoke: cannot read screenshot: {e}")
    sys.exit(1)

st = ImageStat.Stat(im)
std = sum(st.stddev) / 3.0
mean = sum(st.mean) / 3.0
print(f"::notice::smoke_img mean={mean:.1f} std={std:.1f} size={im.size}")
if std < 6.0:
    # จอเปล่า/ครีมเปล่า = regression ที่ v1.0 เคยหลุด — ถ้ายังโหลดก็ retry
    print(f"screen nearly uniform (std={std:.1f}) — retrying or failing")
    sys.exit(2)
print("render-smoke PASS")
sys.exit(0)
