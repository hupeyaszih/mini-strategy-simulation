use strategy_simulation::create_rgb;

use crate::renderer::{Renderer, Vector2};

mod renderer;

fn main() {
    const WIDTH: usize = 255;
    const HEIGHT: usize = 255;

    let mut renderer: Renderer = Renderer::init(Vector2(WIDTH, HEIGHT)).expect("Renderer couldn't be initialized");

    while renderer.is_active() && renderer.get_window().is_open() {
        if renderer.get_window().is_key_down(minifb::Key::Escape) {
            renderer.close();
        }

        for i in renderer.buffer.iter_mut() {
            *i = create_rgb(10, 12, 189);
        }

        renderer.update();
    }
}
