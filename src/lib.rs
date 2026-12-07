pub fn create_rgb(r:u32, g:u32, b:u32) -> u32 {
    (r << 16) | (g << 8) | b
}
