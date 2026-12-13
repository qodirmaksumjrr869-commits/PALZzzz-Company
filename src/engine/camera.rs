use crate::common::V2;

/// Lebar bidang pandang (tan(fov/2)); 0.82 ~ 79 derajat horizontal.
pub const FOV_T: f32 = 0.82;

#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub pos: V2,
    pub angle: f32,
    /// kemiringan pandang vertikal (satuan tan; + = menengadah)
    pub pitch: f32,
    /// tambahan tinggi mata (lompat +, jongkok -)
    pub dy: f32,
}

impl Camera {
    pub fn dir(&self) -> V2 {
        V2::from_angle(self.angle)
    }
    pub fn plane(&self) -> V2 {
        let d = self.dir();
        V2::new(-d.y * FOV_T, d.x * FOV_T)
    }
}
