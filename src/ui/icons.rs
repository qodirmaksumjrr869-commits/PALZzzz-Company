//! Ikon pixel art 10x10 orisinal untuk barang.
use crate::economy::inventory::ItemKind;
use macroquad::prelude::*;

type Art = [&'static str; 10];

const TORCH: Art = ["..........", "......yy..", ".....ywwy.", "....oowy..", "...oooo...", "..dooo....", ".dddo.....", "ddd.......", "dd........", ".........."];
const SCANNER: Art = ["........r.", ".......d..", ".dddddddd.", ".dkkkkkkd.", ".dkgkkkkd.", ".dkkkgkkd.", ".dkkkkkgd.", ".dddddddd.", ".dowdowdd.", ".dddddddd."];
const SUIT: Art = ["...oooo...", "...okko...", "...oooo...", ".oooooooo.", "oo.oddo.oo", "oo.oooo.oo", "...oddo...", "...oooo...", "..oo..oo..", "..dd..dd.."];
const TANK: Art = ["....rr....", "....dd....", "..bbbbbb..", ".bwbbbbbb.", ".bwbbbbbb.", ".bbbbbbbb.", ".bbyyyybb.", ".bbbbbbbb.", ".bbbbbbbb.", "..dddddd.."];
const PACK: Art = ["...dddd...", "..d....d..", ".oooooooo.", "oooooooooo", "oodddddddo", "ooyoooooyo", "oooooooooo", "ooddddddoo", "oooooooooo", ".dddddddd."];
const STUN: Art = ["..y.....y.", "...y...y..", "....yyy...", ".....d....", "....ddd...", "...ooo....", "..ooo.....", ".dod......", "ddd.......", "dd........"];
const PICK: Art = ["..dddddd..", ".d..oo..d.", "d...oo...d", "....oo....", "....oo....", "....oo....", "....oo....", "....oo....", "....oo....", "....dd...."];
const MACHINE: Art = ["..........", ".dddddddd.", ".dwwwwwwd.", ".dwkkkkwd.", ".dwkyykwd.", ".dwwwwwwd.", ".drdgdddd.", ".dddddddd.", ".d......d.", "dd......dd"];
const GEL: Art = ["..........", "....gg....", "...gggg...", "..gwwggg..", ".gwgggggg.", ".gggggkgg.", "gggkgggggg", "gggggggggg", ".gggggggg.", ".........."];
const MEAT: Art = ["..........", "...rrrr...", ".rrppprrr.", "rrpprpprr.", "rpprrrpprr", "rrrrprrrrr", ".rrrrrrrr.", "..drrrrd.w", "....dd..ww", ".........."];
const CRYSTAL: Art = ["....cc....", "...cwcc...", "...cwcc...", ".c.cwcc.c.", "cwccwccccc", "cwccwcccwc", "cwccccccwc", ".ccccccccc", "..dddddd..", ".dddddddd."];
const ROE: Art = ["..........", "....vv....", "..vvwvvv..", "..vwvvvv..", "vvvvvvvvvv", "vwvvddvwvv", "vvvvvvvvvv", ".vvd..dvv.", "..........", ".........."];
const PACKFOOD: Art = ["..........", "dddddddddd", ".wwwwwwww.", ".wggggggw.", ".wgrrrrgw.", ".wgrppr.w.", ".wggggggw.", ".wwwwwwww.", "dddddddddd", ".........."];
const MEDKIT: Art = ["..........", "...dddd...", "...d..d...", ".wwwwwwww.", ".wwwrrwww.", ".wrrrrrrw.", ".wrrrrrrw.", ".wwwrrwww.", ".wwwwwwww.", ".........."];
const CHIP: Art = ["..y.y.y...", ".dddddddd.", "yddddddddy", ".ddggggdd.", "yddgkkgddy", ".ddgkkgdd.", "yddggggddy", ".dddddddd.", "yddddddddy", "..y.y.y..."];
const GOGGLES: Art = ["..........", "..........", ".dd....dd.", "dggggggggd", "dgkkggkkgd", "dgkwggkwgd", ".dgkkggkkd", "..dddddd..", "..........", ".........."];
const BLADE: Art = ["........cc", ".......cwc", "......cwc.", ".....cwc..", "....cwc...", "..dcwc....", "..dd......", ".dod......", "oo........", "o........."];
const BATON: Art = ["........yy", ".......yyy", "......ddy.", ".....dd...", "....dd....", "...dd.....", "..oo......", ".oo.......", "oo........", "o........."];
const HAMMER: Art = [".dddddd...", ".dwwwwd...", ".dddddd...", "...oo.....", "...oo.....", "...oo.....", "...oo.....", "...oo.....", "...oo.....", "...dd....."];
const PISTOL: Art = ["..........", "..........", ".dddddddd.", ".dkkkkkgd.", ".dddddddd.", ".dd.dd....", ".dd.d.....", ".dd.......", ".dd.......", ".........."];
const RIFLE: Art = ["..........", "..........", "..........", "dddddddddd", "dkkkkkgggd", "dddddddddd", "dd..dd....", "dd..d.....", "..........", ".........."];
const CANNON: Art = ["..........", "dddddddddd", "dkkkkkkggd", "dddddddddd", "dddddddddd", "dkkkkkkggd", "dddddddddd", "dd.dd.....", "dd........", ".........."];
const ROPE: Art = ["..........", ".oooooooo.", "oyyyyyyyyo", "o.oooooo.o", "oyyyyyyyyo", "o.oooooo.o", "oyyyyyyyyo", ".oooooooo.", "........o.", ".......o.."];
const HOOK: Art = ["...dd.....", "...dd.....", "...dd.....", "...dd.....", "...dd.....", "d..dd..d..", "dd.dd.dd..", ".dddddd...", "..dddd....", "...dd....."];
const LOCK: Art = ["..........", "...dddd...", "..dd..dd..", "..d....d..", ".wwwwwwww.", ".wwwwwwww.", ".wwwddwww.", ".wwwddwww.", ".wwwwwwww.", ".........."];

fn colour(ch: char) -> Option<Color> {
    let c = match ch {
        'd' => [90, 92, 100],
        'k' => [28, 34, 38],
        'w' => [236, 236, 224],
        'y' => [255, 214, 70],
        'o' => [216, 128, 40],
        'r' => [206, 60, 52],
        'p' => [240, 130, 130],
        'g' => [100, 220, 120],
        'b' => [50, 140, 196],
        'c' => [110, 200, 240],
        'v' => [180, 96, 230],
        _ => return None,
    };
    Some(Color::from_rgba(c[0], c[1], c[2], 255))
}

fn draw_art(art: &Art, x: f32, y: f32, size: f32) {
    let s = size / 10.0;
    for (j, row) in art.iter().enumerate() {
        for (i, ch) in row.chars().enumerate() {
            if let Some(c) = colour(ch) {
                draw_rectangle(x + i as f32 * s, y + j as f32 * s, s.ceil(), s.ceil(), c);
            }
        }
    }
}

fn art_of(k: ItemKind) -> &'static Art {
    use ItemKind as K;
    match k {
        K::Flashlight | K::AdvFlashlight => &TORCH,
        K::MotionScanner | K::ThermalScanner | K::Radar | K::PortableScanner | K::QualityScanner => &SCANNER,
        K::ProtectiveSuit => &SUIT,
        K::OxygenTank | K::OxygenCanister => &TANK,
        K::StorageBackpack => &PACK,
        K::StunDevice => &STUN,
        K::MiningTool => &PICK,
        K::FoodProcessor | K::IndustrialCooker | K::VacuumSealer | K::RefrigeratedStorage | K::PackagingMachine | K::AdvancedLab => &MACHINE,
        K::ProtoplasmGel | K::BioEnergyFood => &GEL,
        K::SporeMeat | K::SyntheticAlienMeat => &MEAT,
        K::CrystalScales | K::Cobaltite | K::Lumium | K::RareCreatureExtract => &CRYSTAL,
        K::GlowGland | K::VoidEssence | K::AncientRoe => &ROE,
        K::AlienProteinPack | K::GalacticNutrientBar | K::PremiumSpaceMeal => &PACKFOOD,
        K::MedKit => &MEDKIT,
        K::DataChip => &CHIP,
        K::BioGoggles => &GOGGLES,
        K::RescueRope => &ROPE,
        K::GrapplingHook => &HOOK,
        K::PlasmaBlade => &BLADE,
        K::ShockBaton => &BATON,
        K::PowerHammer => &HAMMER,
        K::PulsePistol => &PISTOL,
        K::PlasmaRifle => &RIFLE,
        K::ScatterCannon => &CANNON,
    }
}

pub fn item(k: ItemKind, x: f32, y: f32, size: f32) {
    draw_art(art_of(k), x, y, size);
}

pub fn lock(x: f32, y: f32, size: f32) {
    draw_art(&LOCK, x, y, size);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::inventory::ALL_ITEMS;

    #[test]
    fn every_item_has_10x10_art() {
        for k in ALL_ITEMS {
            let a = art_of(*k);
            assert!(a.iter().all(|r| r.chars().count() == 10), "ikon {:?} salah ukuran", k);
        }
    }
}
