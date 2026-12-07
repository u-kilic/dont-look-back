use crate::{
    entity::{hitbox::Hitbox},
    sprites::sprite_manager::SpriteManager,
};

#[allow(dead_code)]
pub struct Player {
    pub sprites: SpriteManager,
    pub hitbox: Hitbox,
    pub health: u8,
}

impl Player {
    pub fn new() -> Self {
        Player {
            sprites: SpriteManager::new(),
            hitbox: Hitbox::new(0.0, 0.0, 0.0, 0.0),
            health: 3,
        } //TODO
    }
}
