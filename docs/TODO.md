> **อัปเดต 2026-12-23:** ตัดสินย้ายเกมไป **Godot 4** (ดู `docs/GODOT_MIGRATION.md`) — งานฝั่งโค้ด = พอร์ตตามเฟส P1–P6; งาน art (เดินสลับขา, แผล, dress-up) ยังทำต่อตามลำดับเดิมเพราะไม่ขึ้นกับ engine

# TODO — งานค้าง (เรียงตามลำดับความสำคัญ)

บันทึกโดย: รอบ feedback 2026-12-23 (ภาพหน้าจอ v0.6+ ปุ่ม nav bar โผล่)

## 1. Android: จอดำไม่เต็มจอ / ปุ่ม Home-Back โผล่ (คุณขอ 2026-12-23)
- **อาการ:** เกมไม่เต็มจอมีแถบ nav bar ของมือถือ (ปุ่ม Back/Home/Recent) โผล่ → เผลอกดแล้วหลุด/ออกจากเกมได้
- **สาเหตุ:** `fullscreen = true` ใน Cargo.toml ซ่อนเฉพาะ status bar — nav bar ยังอยู่ (ดูจาก screenshot)
- **วิธีแก้ (แผน):**
  1. ซ่อน nav bar = Immersive sticky mode — เรียก `View.setSystemUiVisibility` (API <30) / `WindowInsetsController.hide(systemBars)` (API ≥30) ผ่าน JNI บน UI thread
  2. เพิ่ม target-specific deps: `jni` + `ndk-context` เฉพาะ `cfg(target_os = "android")` (desktop/CI test ไม่กระทบ)
  3. โมดูลใหม่ `src/android_ui.rs`: `hide_system_ui()` — เรียกจาก `main()` หลัง start, ใช้ `runOnUiThread` (วิธี proxy Runnable ผ่าน JNI)
  4. ตรวจว่า `AKEYCODE_BACK` ไม่ kill activity (ตอนนี้ฝั่งเกม `screens.rs:97` รับ `KeyCode::Back` = ย้อนหน้า UI อย่างเดียว ✓, ต้องเช็คว่า miniquad consume event ด้วย — ถ้าใช่ BACK = ปลอดภัยเหลือแค่ซ่อน nav bar)
  5. ทดสอบบน emulator Android 13 (CI smoke) + เครื่องจริง
- **หมายเหตุ:** แก้แล้ว APK job (compile android target) = ด่านตรวจโค้ด JNI เพราะใน sandbox ไม่มี cargo

## 2. ปิดงาน art ค้าง (งบ image generation /รอบ)
- [ ] regen `punch.png` (ชาย) — ผมหยิกเพี้ยน ต้องตรง anchor เป๊ะ
- [ ] regen `blade_swing.png` (ชาย) — ตอนนี้ยังเป็น PIL fallback (สไตล์ไม่ตรงแผ่นอื่น)
- [ ] (ประเมิน) stride ฝั่ง N/S ของ plain เด็กชายยังเบา — ถ้าคุณทบว่าไม่ขยับพอ ย้ำ regen

## 3. ระบบแต่งตัวรองรับครบ (Look17 ช่อง)
- **สถานะตอนนี้:** ภาพแสดงผลจริง = สีเสื้อ 14 แบบ (เปลี่ยนแถว atlas ผ่าน `col[S_TOP]`) + หมวกวาดสด (`S_HAT`) + เพศ — ช่องอื่น (หน้ากาก/เกราะ/ถุงมือ/ผม/หน้า) ยังไม่มีผลกับภาพ
- **แผน:** overlay sprite วาดทับตาม anchor หัว/ตัว (generate แยกชิ้นเหมือน hat) → เพิ่มทีละช่อง, เริ่มจาก S_MASK + S_HAIR (เห็นชัดสุด)

## 4. บาดแผลตามชนิดอาวุธ (คุณขอ)
- generate wound decals 4 แบบ: ฟัน (รอยดาบ), ชก/ช้ำ (บวม), กระสุน (รู), ไฟ (แผลไหม้)
- ระบบ: actor เก็บ `wound_family + wound_t` ตอนโดน → render แปะ decal บนลำตัว + จางตามเวลา (แทนจุดเลือด procedural ปัจจุบัน)

## 5. (อนาคต) pseudo-3D ของในแมพ
- art ล้วน: ตึก/ต้นไม้/กล่อง มีหน้าบน-หน้าข้าง = ดู3D โดย engine เดิม — ปลอดภัย ไม่แตะโค้ดเกม (แผน Phase 1 ที่คุณสนใจ)
