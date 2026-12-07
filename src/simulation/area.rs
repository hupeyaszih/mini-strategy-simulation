use crate::{renderer::Vector2, simulation::country::Country};

pub struct Area {
    id: u32,
    position: Vector2,
    owner: Option<u32>,
}

impl Area {
    pub fn init(id: u32, position: Vector2, owner: Option<u32>) -> Self {
        Self { id, position, owner }
    }

    pub fn get_position(&self) -> Vector2 {
        Vector2(self.position.0, self.position.1)
    }

    pub fn get_owner_id(&self) -> Option<u32> {
        self.owner
    }

    pub fn set_owner_id(&mut self, new_owner: u32) {
        self.owner = Some(new_owner);
    }

    pub fn get_id(&self) -> u32 {
        self.id
    }
}
