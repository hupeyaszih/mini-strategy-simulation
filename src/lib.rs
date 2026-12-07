pub struct Color(pub u32, pub u32, pub u32);

pub fn create_rgb(color: Color) -> u32 {
    (color.0 << 16) | (color.1 << 8) | color.2
}

pub fn get_rand_color() -> Color {
    Color(rand::random_range(0..=255), rand::random_range(0..=255), rand::random_range(0..=255))
}
