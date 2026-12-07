use crate::{entity::hitbox::Hitbox, sprites::sprite_manager::SpriteManager};

# [allow(dead_code)]
#[derive(Clone)]
pub struct Creature {
    pub sprites: SpriteManager,
    pub hitbox: Hitbox,
    pub health: u8,
}

# [allow(dead_code)]
impl Creature {
    pub fn new() -> Self {
        unimplemented!();
    }
}
