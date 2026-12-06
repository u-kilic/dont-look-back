use crate::{entity::entity::Hitbox, sprites::sprite_manager::SpriteManager};

#[derive(Clone)]
pub struct Creature {
    pub sprites: SpriteManager,
    pub hitbox: Hitbox,
    pub health: u8,
}

impl Creature {
    pub fn new() -> Creature {
        unimplemented!();
    }
}
