use crate::entity::creature::Creature;
use crate::entity::hitbox::Hitbox;
use crate::player::player::Player;
use crate::sprites::sprite_manager::{Sprite, SpriteManager};

# [allow(dead_code)]
#[derive(Clone)]
pub struct Projectile {
    pub hitbox: Hitbox,
    pub sprite: SpriteManager,
    hits_player: bool,
    creature_effect: fn(crea: Creature), // should probably be changed
    player_effect: fn(pl: Player),
}
