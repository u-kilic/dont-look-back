use crate::entity::creature::Creature;
use crate::entity::entity::Hitbox;
use crate::player::player::Player;
use crate::sprites::sprite_manager::{Sprite, SpriteManager};

# [allow(dead_code)]
#[derive(Clone)]
pub struct Projectile {
    hitbox: Hitbox,
    sprite: SpriteManager,
    hits_player: bool,
    creature_effect: fn(crea: Creature), // should probably be changed
    player_effect: fn(pl: Player),
}
