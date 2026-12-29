use ggez::graphics::Image;
use serde::{Deserialize, Serialize};

use crate::{
    entity::{
        creature::Creature, hitbox::Hitbox, item::ItemDrop, player::Player, projectile::Projectile,
    },
    game::map::{spawn_end_point::PositionSpawnEnd, tile_map::TileMap},
};

#[allow(dead_code)]
const DEFAULT_GRAVITY: f32 = 1.0;

#[allow(dead_code)]
#[derive(Debug, Serialize, Deserialize)]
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
