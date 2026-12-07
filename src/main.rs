use strategy_simulation::*;

use crate::renderer::{Renderer, Vector2};

mod renderer;
mod simulation;

fn main() {
    const WIDTH: usize = 160;
    const HEIGHT: usize = 90;
    const DIMENSIONS: Vector2 = Vector2(WIDTH, HEIGHT);
    const COUNTRY_COUNT: usize = 3;


    // init simulation
    let mut simulation: simulation::Simulation = simulation::Simulation::init(COUNTRY_COUNT, DIMENSIONS);

    // rendering and update
    let mut renderer: Renderer = Renderer::init(DIMENSIONS).expect("Renderer couldn't be initialized");

    while renderer.is_active() && renderer.get_window().is_open() {
        if renderer.get_window().is_key_down(minifb::Key::Escape) {
            renderer.close();
        }

        renderer.update(&simulation);
    }
}
