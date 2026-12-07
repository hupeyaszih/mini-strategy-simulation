use minifb::{Window, Scale, WindowOptions};
use strategy_simulation::{Color, create_rgb};

use crate::simulation::{Simulation, get_country_color};

#[derive(Debug)]
pub enum RendererError {
    InitializationError,
}

pub struct Vector2(pub usize, pub usize);

pub struct Renderer {
    pub buffer: Vec<u32>,
    window: Window,
    dimensions: Vector2,

    active: bool,
}

impl Renderer {
    pub fn init(dimensions: Vector2) -> Result<Renderer, RendererError> {
        let buffer: Vec<u32> = vec![0; dimensions.0 * dimensions.1];

        let mut options = WindowOptions::default();
        options.scale = Scale::X2;
        options.resize = true;

        let mut window = match Window::new("Strategy Simulation - Hupeyaszih", dimensions.0, dimensions.1, options) {
            Ok(window) => window,
            Err(err) => {
                println!("Renderer initialization error: {}", err);
                return Err(RendererError::InitializationError)
            }
        };
        window.set_target_fps(60);

        Ok(Self { buffer, window, dimensions, active: true})
    }

    pub fn update(&mut self, simulation:&Simulation) {
        for area in simulation.get_areas().iter() {
            let owner_id: usize = match area.get_owner_id() {
                Some(id) => id as usize,
                None => continue,
            };

            let owner = match simulation.get_country_by_id(owner_id) {
                Some(country) => country,
                None => continue,
            };

            let color = get_country_color(&owner);
            let position = area.get_position();

            self.set_pixel(position, color);
        }

        self.window.update_with_buffer(&self.buffer, self.dimensions.0, self.dimensions.1).unwrap();
    }

    pub fn set_pixel(&mut self, position: Vector2, color: Color) {
        let index = position.1 * self.dimensions.0 + position.0;
        self.buffer[index] = create_rgb(color);
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    pub fn close(&mut self) {
        self.active = false;
    }

    pub fn get_window(&self) -> &Window {
        &self.window
    }
}
