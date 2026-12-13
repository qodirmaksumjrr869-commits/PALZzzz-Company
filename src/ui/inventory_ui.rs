use crate::ui::text::{draw_text};
use super::*;
use crate::common::clip;
use crate::economy::inventory::{EquipSlot, ItemKind};
use crate::player::equipment::effects;
use crate::world::{Cmd, World};

fn slot_name(s: EquipSlot) -> &'static str {
    match s {
        EquipSlot::Light => "Senter",
        EquipSlot::Suit => "Pakaian",
        EquipSlot::Tank => "Tabung O2",
        EquipSlot::Pack => "Ransel",
        EquipSlot::Scanner => "Scanner",
        EquipSlot::Radar => "Radar",
        EquipSlot::Stun => "Senjata",
        EquipSlot::Mining => "Alat Tambang",
        EquipSlot::Eyes => "Kacamata",
        EquipSlot::Portable => "Scanner Portabel",
    }
}

/// Tab 0 = inventaris, tab 1 = equipment (pasang/lepas).
pub fn draw(ps: &mut PanelState, w: &World, me: u32, tap: Option<Vec2>) -> PanelOut {
    let mut out = PanelOut::default();
    let (area, closed) = frame(if ps.tab == 0 { "INVENTORI" } else { "EQUIPMENT ROOM" }, tap);
    out.close = closed;
    let p = match w.player(me) {
        Some(p) => p,
        None => return out,
    };
    let fx = effects(&p.inv, &w.company.ship.upgrades);
    let area = tabs(area, &["Inventori", "Equipment"], &mut ps.tab, tap);
    draw_text(
        &format!("Berat {:.1}/{:.1} kg   O2 maks {:.0}   Cahaya {:.0} m", p.inv.weight(), p.inv.capacity(fx.cap_bonus), fx.oxygen_max, fx.light),
        area.x,
        area.y + u() * 14.0,
        u() * 14.0,
        WHITE,
    );
    let area = Rect::new(area.x, area.y + u() * 20.0, area.w, area.h - u() * 20.0);
    let mut list: Vec<Row> = Vec::new();
    let mut cmds: Vec<Option<Cmd>> = Vec::new();
    for s in &p.inv.stacks {
        let d = s.kind.def();
        let eq = p.inv.is_equipped(s.kind);
        if ps.tab == 1 && d.slot.is_none() {
            continue;
        }
        let (label, cmd) = if d.slot.is_some() {
            if eq {
                ("Lepas", Some(Cmd::Unequip(s.kind)))
            } else {
                ("Pasang", Some(Cmd::Equip(s.kind)))
            }
        } else if matches!(s.kind, ItemKind::MedKit | ItemKind::OxygenCanister) {
            ("Pakai", Some(Cmd::Use(s.kind)))
        } else {
            ("-", None)
        };
        let slot = d.slot.map(slot_name).unwrap_or(d.cat.name());
        list.push(Row {
            title: format!("{} x{}{}", d.name, s.qty, if eq { "  [DIPASANG]" } else { "" }),
            sub: format!("{} | {:.1} kg | {} | {}", slot, d.weight * s.qty as f32, d.rarity.name(), clip(d.desc, 40)),
            action: label.to_string(),
            enabled: cmd.is_some(),
        });
        cmds.push(cmd);
    }
    if list.is_empty() {
        draw_text("Kosong.", area.x + u() * 6.0, area.y + u() * 30.0, u() * 16.0, c_dim());
    }
    if let Some(i) = rows(area, &list, &mut ps.page, 5, tap) {
        if let Some(Some(c)) = cmds.get(i) {
            out.cmds.push(c.clone());
        }
    }
    out
}
