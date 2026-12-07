use strategy_simulation::Color;

use crate::simulation::{Simulation, area::Area};

pub struct Country {
    name: String,
    id: u32,
    pub color: Color,
    pub area_ids: Vec<u32>,
    capital_id: u32,
}

impl Country {
    pub fn init(simulation:&mut Simulation, id: u32, name: String, color: Color, capital_area_id:u32) -> Self {
        let mut area_ids: Vec<u32> = vec![capital_area_id];
        let mut country = Self {name, id, color, area_ids, capital_id: capital_area_id};

        let area = simulation.get_area_by_id(capital_area_id as usize);
        simulation.counquer_area(&mut country, area.get_id());

        country
    }

    pub fn set_area_free(&mut self, area_id: u32) {
        let mut index = 0;
        for i in self.area_ids.iter() {
            if *i != area_id {
                index += 1;
                continue;
            }
            index += 1;

            self.area_ids.remove(index);
            break;
        }
    }

    pub fn get_id(&self) -> u32 {
        self.id
    }

}
