mod country;
mod area;

use country::Country;
use strategy_simulation::{Color, get_rand_color};

use crate::{renderer::Vector2, simulation::area::Area};

pub struct Simulation {
    countries: Vec<Country>,
    areas: Vec<Area>,
}

impl Simulation {
    pub fn init(country_count: usize, dimensions: Vector2) -> Self {
        let area_count = dimensions.0 * dimensions.1;
        let mut areas: Vec<Area> = Vec::with_capacity(area_count);
        for x in 0..dimensions.0 {
            for y in 0..dimensions.1 {
                let area = Area::init(areas.len() as u32, Vector2(x, y), None);
                areas.push(area);
            }
        }

        let mut countries: Vec<Country> = Vec::with_capacity(country_count);
        let mut simulation = Self {countries, areas};
        for i in 0..country_count {
            let id = simulation.countries.len() as u32;
            let country = Country::init(&mut simulation, id, String::from("bla bla country"), get_rand_color(), rand::random_range(0..(area_count as u32)));
            simulation.countries.push(country);
        }

        simulation
    }

    pub fn counquer_area(&mut self, conqueror_country: &mut Country, area_id: u32) {
        let mut area = self.get_area_by_id_mut(area_id as usize);
        let area_id = area.get_id();
        let old_owner = area.get_owner_id();

        conqueror_country.area_ids.push(area_id);
        area.set_owner_id(conqueror_country.get_id());

        match old_owner {
            Some(old_owner) => {
                let old_country = self.get_country_by_id_mut(old_owner as usize).unwrap();
                old_country.set_area_free(area_id);
            }
            None => ()
        }
    }

    pub fn get_countries(&self) -> &Vec<Country> {
        &self.countries
    }

    pub fn get_areas(&self) -> &Vec<Area> {
        &self.areas
    }

    pub fn get_country_by_id_mut(&mut self, id: usize) -> Option<&mut Country> {
        self.countries.get_mut(id)
    }

    pub fn get_country_by_id(&self, id: usize) -> Option<&Country> {
        self.countries.get(id)
    }

    pub fn get_area_by_id_mut(&mut self, id: usize) -> &mut Area {
        &mut self.areas[id]
    }

    pub fn get_area_by_id(&self, id: usize) -> &Area {
        &self.areas[id]
    }

}

pub fn get_country_color(country: &Country) -> Color {
    Color(country.color.0, country.color.1, country.color.2)
}
