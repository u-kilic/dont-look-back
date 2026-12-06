use crate::{object::object::Hitbox, sprites::sprite_manager::SpriteManager};

pub struct Creature {
    pub sprites: SpriteManager,
    pub hitbox: Hitbox,
    pub health: u8,
}

impl Creature {
    pub fn new() {
        unimplemented!();
    }
}
