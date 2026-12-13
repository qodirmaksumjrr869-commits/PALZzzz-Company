//! Save/Load lokal (JSON), 3 slot + pengaturan. Ada versioning, penulisan atomik, dan penanganan file rusak.
use crate::ui::settings::Settings;
use crate::world::World;
use crate::planets::Location;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

pub const SAVE_VERSION: u32 = 1;
pub const ANDROID_DIR: &str = "/data/data/com.palzzzyy.company/files";

#[derive(Serialize, Deserialize)]
struct SaveFile {
    version: u32,
    world: World,
}

pub fn dir() -> PathBuf {
    if cfg!(target_os = "android") && fs::create_dir_all(ANDROID_DIR).is_ok() {
        return PathBuf::from(ANDROID_DIR);
    }
    PathBuf::from(".")
}

fn slot_path(slot: usize) -> PathBuf {
    dir().join(format!("slot{}.json", slot + 1))
}

/// Simpan dunia ke slot (hanya posisi aman: di pesawat).
pub fn save(slot: usize, world: &World) -> Result<(), String> {
    let mut w = world.clone();
    if w.location != Location::Ship {
        for p in w.players.iter_mut() {
            if !p.aboard {
                p.pos = crate::world::SHIP_SPAWN;
            }
        }
        w.door_open = false;
    }
    for p in w.players.iter_mut() {
        p.aboard = false;
    }
    w.location = Location::Ship;
    w.ship_pos = None;
        w.ship_heading = 0.0;
    w.aliens.clear();
    w.ground.clear();
    w.company.ship.travel = None;
    let file = SaveFile { version: SAVE_VERSION, world: w };
    let json = serde_json::to_string(&file).map_err(|e| e.to_string())?;
    let path = slot_path(slot);
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, json).map_err(|e| format!("Gagal menulis save: {}", e))?;
    fs::rename(&tmp, &path).map_err(|e| format!("Gagal menyimpan: {}", e))?;
    Ok(())
}

/// Konversi data lama ke versi sekarang (versi 1 = format awal).
fn migrate(mut v: serde_json::Value) -> Result<serde_json::Value, String> {
    let ver = v.get("version").and_then(|x| x.as_u64()).unwrap_or(0) as u32;
    if ver > SAVE_VERSION {
        return Err("Save dibuat oleh versi game yang lebih baru".to_string());
    }
    if ver < 1 {
        if let Some(o) = v.as_object_mut() {
            o.insert("version".to_string(), serde_json::json!(1));
        }
    }
    Ok(v)
}

pub fn load(slot: usize) -> Result<World, String> {
    let path = slot_path(slot);
    let text = fs::read_to_string(&path).map_err(|_| "Slot kosong".to_string())?;
    let parsed: Result<SaveFile, String> = serde_json::from_str::<serde_json::Value>(&text)
        .map_err(|e| e.to_string())
        .and_then(migrate)
        .and_then(|v| serde_json::from_value::<SaveFile>(v).map_err(|e| e.to_string()));
    match parsed {
        Ok(f) => Ok(f.world),
        Err(e) => {
            // file rusak: pindahkan agar tidak menimpa/terus gagal
            let _ = fs::rename(&path, path.with_extension("corrupt"));
            Err(format!("Save rusak, dipindahkan ke .corrupt ({})", e))
        }
    }
}

/// Ringkasan slot untuk menu (None = kosong).
pub fn slot_info(slot: usize) -> Option<String> {
    let text = fs::read_to_string(slot_path(slot)).ok()?;
    let f: SaveFile = serde_json::from_str(&text).ok()?;
    Some(format!("{} | {}", crate::common::clock_text(f.world.time), crate::common::fmt_cr(f.world.company.credits)))
}

pub fn load_settings() -> Settings {
    let path = dir().join("settings.json");
    match fs::read_to_string(path) {
        Ok(t) => serde_json::from_str(&t).unwrap_or_default(),
        Err(_) => Settings::default(),
    }
}

pub fn save_settings(s: &Settings) {
    if let Ok(j) = serde_json::to_string(s) {
        let _ = fs::write(dir().join("settings.json"), j);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn world_roundtrips_through_json() {
        let mut w = World::new(7);
        w.add_player("A");
        w.company.credits = 4321;
        let file = SaveFile { version: SAVE_VERSION, world: w };
        let json = serde_json::to_string(&file).unwrap();
        let v = migrate(serde_json::from_str(&json).unwrap()).unwrap();
        let back: SaveFile = serde_json::from_value(v).unwrap();
        assert_eq!(back.world.company.credits, 4321);
        assert_eq!(back.world.players.len(), 1);
    }

    #[test]
    fn newer_version_rejected() {
        let v = serde_json::json!({"version": 99});
        assert!(migrate(v).is_err());
    }
}
