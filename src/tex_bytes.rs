//! bytes ของ texture ทุกไฟล์ — preload จาก assets dir ตอน start แล้วค่อยสร้าง Texture2D
//! เดิมใช้ include_bytes! ซึ่งฝังรูปเข้า .so ทั้ง 3 ABI แล้ว assets/ ยังถูกแพ็กซ้ำอีก 1 เท่า
//! = APK ใหญ่ 4 เเท่าของรูปจริง (v0.7 = 58MB ทั้งที่รูปรวมแค่ ~13MB) — โหลดจาก assets ทีเดียวพอ
use std::cell::RefCell;
use std::collections::HashMap;

/// path เทียบกับราก assets (ตรงกับฝั่ง Android; PC เรียก set_pc_assets_folder("assets") ให้ตรงกัน)
pub const ALL: [&str; 24] = [
    "characters.png", "portraits.png", "props.png", "tiles.png",
    "ui/joysticks/stick_base.png", "ui/joysticks/stick_knob.png",
    "ui/combat/melee.png", "ui/combat/reload.png", "ui/combat/throw.png",
    "ui/combat/dodge.png", "ui/combat/swap.png", "ui/combat/sneak.png",
    "ui/world/interact.png", "ui/world/vehicle.png", "ui/world/pickup.png", "ui/world/craft.png",
    "ui/vehicle/gas.png", "ui/vehicle/brake.png", "ui/vehicle/drift.png",
    "ui/vehicle/exit.png", "ui/vehicle/repair.png",
    "ui/slots/slot.png", "ui/slots/heal.png", "ui/slots/pause.png",
];

thread_local! {
    static STORE: RefCell<HashMap<&'static str, Vec<u8>>> = RefCell::new(HashMap::new());
}

/// ฝาก bytes ที่ preload ไว้ (เรียกจาก main ก่อน App::new)
pub fn put(path: &'static str, bytes: Vec<u8>) {
    STORE.with(|s| s.borrow_mut().insert(path, bytes));
}

/// หยิบ bytes ไปสร้าง texture — เอาออกจาก store ด้วย ไม่กิน RAM ค้างหลัง upload แล้ว
pub fn take(path: &'static str) -> Vec<u8> {
    STORE.with(|s| {
        s.borrow_mut()
            .remove(path)
            .unwrap_or_else(|| panic!("texture bytes not preloaded: {path}"))
    })
}
