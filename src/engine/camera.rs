use crate::common::V2;

/// Lebar bidang pandang (tan(fov/2)); 0.66 ~ 66 derajat.
pub const FOV_T: f32 = 0.66;

#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub pos: V2,
    pub angle: f32,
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
