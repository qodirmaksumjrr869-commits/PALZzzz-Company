/// Tahap produksi berdasarkan progres 0..1: pengolahan -> memasak -> pengemasan.
pub fn stage_name(frac: f32) -> &'static str {
    if frac < 0.4 {
        "Pengolahan"
    } else if frac < 0.8 {
        "Memasak"
    } else if frac < 1.0 {
        "Pengemasan"
    } else {
        "Selesai (menunggu ruang storage)"
    }
}
