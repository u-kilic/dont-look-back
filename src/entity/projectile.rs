use crate::entity::creatures::creature::Creature;
use crate::entity::hitbox::Side;
use crate::entity::hitbox::{Collidable, CollisionType, Hitbox};
use crate::entity::creatures::orpheus::Player;
use crate::sprites::sprite_manager::SpriteManager;

#[allow(dead_code)]
#[derive(Clone)]
pub struct Projectile {
    pub hitbox: Hitbox,
    pub sprite: SpriteManager,
    hits_player: bool,
    creature_effect: fn(crea: Creature), // should probably be changed
    player_effect: fn(pl: Player),
}

impl Collidable for Projectile {
    fn get_hitbox(&self) -> &Hitbox {
        &self.hitbox
    }

    fn get_hitbox_mut(&mut self) -> &mut Hitbox {
        &mut self.hitbox
    }

    fn collision_type(&self) -> CollisionType {
        CollisionType::ProjectileC
    }

    #[allow(unused_variables)]
    fn on_collision(&mut self, collider: CollisionType, direction: Side) {}

    fn is_moving(&self) -> bool {
        true
    }
}
