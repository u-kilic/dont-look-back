use crate::entity::collision::{Collidable, CollisionType};
use crate::entity::destroyable::Destroyable;
use crate::entity::hitbox::{Hitbox, Side, hbox_from};
use crate::game::map::position::{Position, XGame, YGame};
use crate::sprites::sprite_manager::SpriteManager;
#[allow(dead_code)]
#[derive(Clone)]
pub struct Projectile {
    pub hitbox: Hitbox,
    pub sprite: SpriteManager,
    hits_player: bool,
    destroyed: bool,
    pos: Position,
    w: XGame,
    h: YGame,
}

impl Collidable for Projectile {
    fn get_hitbox(&self) -> Hitbox {
        hbox_from(self.pos, self.w, self.h)
    }

    fn collision_type(&self) -> CollisionType {
        CollisionType::ProjectileC
    }

    #[allow(unused_variables)]
    fn on_collision(&mut self, collider: CollisionType, direction: Side) {
        match collider {
            CollisionType::PlayerC => {
                if self.hits_player {
                    self.destroy();
                }
            }
            CollisionType::CreatureC => {
                if !self.hits_player {
                    self.destroy();
                }
            }
            CollisionType::TileC(_) => {
                self.destroy();
            }
            _ => {}
        }
    }
}

impl Destroyable for Projectile {
    fn is_destroyed(&self) -> bool {
        self.destroyed
    }
    fn on_destroy(&self) {
        // explosion anim or something?
    }
    fn set_destroy(&mut self, b: bool) {
        self.destroyed = b;
    }
}
