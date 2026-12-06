use crate::entity::creature::Creature;
use crate::entity::entity::Hitbox;
use crate::player::player::Player;
use crate::sprites::sprite_manager::Sprite;

pub struct Projectile {
    hitbox:Hitbox,
    sprite:Sprite,
    hits_player:bool,
    creature_effect:fn(crea:Creature), //idk, doesn't seem right
    player_effect:fn(pl:Player),
}