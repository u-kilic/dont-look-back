use crate::{entity::{hitbox::{Collidable, CollisionType, Hitbox}, movement::Side}, sprites::sprite_manager::SpriteManager};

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

impl Collidable for Player {
    fn get_hitbox(&self) -> &Hitbox {
        &self.hitbox
    }

    fn get_hitbox_mut(&mut self) -> &mut Hitbox {
        &mut self.hitbox
    }

    fn collision_type(&self) -> CollisionType {
        CollisionType::PlayerC
    }

    #[allow(unused_variables)]
    fn on_collision(&mut self, collider: CollisionType, direction: Side) {
        match collider {
            CollisionType::TileC => {
                match direction {
                    Side::Down => {
                        self.vy = self.vy.min(0.0);
                    }
                    Side::Up => {
                        self.vy = self.vy.max(0.0);
                    }
                    Side::Left => {
                        self.vx = self.vx.min(0.0);
                    }
                    Side::Right => {
                        self.vx = self.vx.max(0.0);
                    }
                }
            },
            _ => {}
        }
    }
}