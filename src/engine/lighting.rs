#[derive(Clone, Copy, Debug)]
pub struct Atmosphere {
    pub ceiling: [u8; 3],
    pub floor: [u8; 3],
    pub fog: [u8; 3],
    pub fog_density: f32,
    pub ambient: f32,
    pub walls: [[u8; 3]; 4],
    /// 0 = interior (pesawat), 1 Mars, 2 Venus, 3 Mercury, 4 Titan, 5 Neptune, 6 Uranus (luar ruangan, ada langit)
    pub theme: u8,
}

