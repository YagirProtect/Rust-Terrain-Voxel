pub(crate) fn from_u8_rgb(r: u8, g: u8, b: u8) -> u32 {
    let (r, g, b) = (r as u32, g as u32, b as u32);
    (r << 16) | (g << 8) | b
}

pub(crate) fn u32_to_rgb(x: u32) -> [u8; 3] {
    [(x >> 16) as u8, (x >> 8) as u8, (x >> 0) as u8]
}