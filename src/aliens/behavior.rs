//! Aturan perilaku per kelas alien.
use super::species::AlienClass;

/// Apakah alien menyadari pemain (sebelum cek garis pandang).
pub fn notices(class: AlienClass, dist: f32, detect: f32, noisy: bool, provoked: f32) -> bool {
    let r = if noisy { detect * 1.4 } else { detect };
    let angry = provoked > 0.0 && dist < detect * 2.0;
    match class {
        AlienClass::Passive => angry,
        _ => dist < r || angry,
    }
}

pub fn flees(class: AlienClass) -> bool {
    class == AlienClass::Rare
}

pub fn territorial(class: AlienClass) -> bool {
    class == AlienClass::Defensive
}

pub fn hides(class: AlienClass) -> bool {
    class == AlienClass::Ambush
}

/// jarak maksimum dari sarang saat mengejar (alien teritorial)
pub const LEASH: f32 = 12.0;
