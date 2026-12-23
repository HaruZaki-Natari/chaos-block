# แผนย้ายไป Godot 4 (ตัดสินใจ 2026-12-23 — เหตุผล: ไม่มี visual editor, UI/แอนิเมชันแก้ยาก, รอบทำงานช้า)

## คงไว้ 100%
- ภาพทุกชุด `assets/` (characters atlas80×72, props, tiles, portraits, ui) + `gen/` + `tools/` Python (ตัดชีต/วัดผล)
- design ทั้งหมด: Look17ช่อง, weapon families, save format, district map, สเปก UI จากโค้ด Rust (อ่านเป็นเทียบ)
- CI philosophy: headless gate (Rust มี cargo test → Godot มี headless import/run check)

## เขียนใหม่ (GDScript)
| เฟส | เนื้อหา | สถานะ |
|---|---|---|
| P1 | skeleton: project + main scene + player เดิน + kamera + CI check | **รอบนี้** |
| P2 | world: TileMap จาก tiles.png, props/furniture, 3/4 view, minimap | minimap ✅ v0.8.5 |
| P3 | combat: weapon families, แอนิเมชัน (เดินสลับขาตาม feedback, swing, punch) | |
| P4 | UI ทั้งหมด: title มีแอนิเมชัน, เมนู, dress-up, HUD, pause/map/shop/talk | |
| P5 | ระบบ: inventory, events, save(JSON), audio zones, tutorial | |
| P6 | export APK (CI: godot export android) → แทนที่ Rust APK | |

## กติกา
- UI text = English, comment/docs = Thai (คงเดิม)
- art = generate_image เท่านั้น (ไม่ตัดแปะ) — คงเดิม
- Rust `src/` = legacy อ่านอ้างอิงได้ ห้ามลบ (ย้ายเสร็จค่อย archive)
- Godot binary = CI เท่านั้น (sandbox ไม่มี) — ด่าน = `.github/workflows/godot.yml`
