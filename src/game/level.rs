use ggez::graphics::Image;

use crate::{
    entity::{
        creature::Creature, hitbox::Hitbox, item::ItemDrop, player::Player, projectile::Projectile,
    },
    game::map::{spawn_end_point::PositionSpawnEnd, tile_map::TileMap},
};

#[allow(dead_code)]
const DEFAULT_GRAVITY: f32 = 1.0;

#[allow(dead_code)]
pub struct Level {
    pub player: Player,
    pub tile_map: TileMap,
    //pub pixel_map: PixelMap,
    pub creatures: Vec<Creature>,
    pub enemy_projectiles: Vec<Projectile>,
    pub player_projectiles: Vec<Projectile>,
    pub items: Vec<ItemDrop>,
    pub gravity: f32, // a multiplier on normal gravity, default 1
    pub background: Image,
    pub spawn_end_point: PositionSpawnEnd,
    pub winbox: Hitbox,
}

#[allow(dead_code)]
/// way simpler Level struct for early stages of the game
pub struct TestLevel {
    pub player: Player,
    pub gravity: f32, // a multiplier on normal gravity, default 1
    pub spawn_end_point: PositionSpawnEnd,
    pub winbox: Hitbox,
}

impl TestLevel {
    #[allow(dead_code)]
    pub fn new(gravity: f32, spawn_end_point: PositionSpawnEnd) -> Self {
        TestLevel {
            player: Player::spawn_new(spawn_end_point.spawn_point, gravity),
            gravity,
            spawn_end_point,
            winbox: Hitbox::new(50.0, 50.0, 50.0, 50.0),
        }
    }
}

#[allow(dead_code)]
impl Level {
    pub fn new(
        tile_map: TileMap,
        creatures: Vec<Creature>,
        gravity: f32,
        background: Image,
        spawn_end_point: PositionSpawnEnd,
        winbox: Hitbox,
    ) -> Self {
        Level {
            player: Player::spawn_new(spawn_end_point.spawn_point, gravity),
            enemy_projectiles: Vec::new(),
            player_projectiles: Vec::new(),
            items: Vec::new(),
            tile_map,
            creatures,
            gravity,
            background,
            spawn_end_point,
            winbox,
        }
    }
}
