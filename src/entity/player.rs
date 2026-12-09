use crate::{entity::hitbox::Hitbox, sprites::sprite_manager::SpriteManager};

const max_speed: f32 = 10.0;
const acceleration: f32 = 100.0; //how fast the player gets faster
const friction: f32 = 100.0; //how fast the player stops
const gravity: f32 = 3.0;

#[allow(dead_code)]
pub struct Player {
    pub sprites: SpriteManager,
    pub hitbox: Hitbox,
    pub health: u8,

    pub x: f32,
    pub y: f32,
    pub vx: f32, //current horizontal velocity
    pub vy: f32, //current vertical velocity


}

impl Player {
    pub fn new() -> Self {
        Player {
            sprites: SpriteManager::new(),
            hitbox: Hitbox::new(0.0, 0.0, 0.0, 0.0),
            health: 3,
            x: 0.0,
            y: 0.0,
            vx: 0.0,
            vy: 0.0,
        } //TODO
    }
}
