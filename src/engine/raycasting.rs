use crate::common::V2;
use crate::planets::Map;

pub struct Hit {
    pub dist: f32,
    pub side: bool,
    pub cell: u8,
    pub wall_x: f32,
}

/// DDA raycast. Jarak yang dikembalikan sudah tegak lurus terhadap bidang kamera (tanpa fisheye).
pub fn cast(map: &Map, origin: V2, dir: V2) -> Hit {
    let mut mx = origin.x.floor() as i32;
    let mut my = origin.y.floor() as i32;
    let ddx = if dir.x == 0.0 { 1e30 } else { (1.0 / dir.x).abs() };
    let ddy = if dir.y == 0.0 { 1e30 } else { (1.0 / dir.y).abs() };
    let (step_x, mut side_x) = if dir.x < 0.0 {
        (-1, (origin.x - mx as f32) * ddx)
    } else {
        (1, (mx as f32 + 1.0 - origin.x) * ddx)
    };
    let (step_y, mut side_y) = if dir.y < 0.0 {
        (-1, (origin.y - my as f32) * ddy)
    } else {
        (1, (my as f32 + 1.0 - origin.y) * ddy)
    };
    let mut side = false;
    let mut guard = 0;
    loop {
        if side_x < side_y {
            side_x += ddx;
            mx += step_x;
            side = false;
        } else {
            side_y += ddy;
            my += step_y;
            side = true;
        }
        let c = map.cell(mx, my);
        if c != 0 || guard > 160 {
            let dist = if !side { side_x - ddx } else { side_y - ddy };
            let dist = dist.max(0.01);
            let wx = if !side { origin.y + dist * dir.y } else { origin.x + dist * dir.x };
            return Hit { dist, side, cell: c.max(1), wall_x: wx - wx.floor() };
        }
        guard += 1;
    }
}
