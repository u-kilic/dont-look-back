use crate::{
    entity::{
        collision::{Collidable, CollisionType},
        hitbox::{Hitbox, Side, hbox_from},
    },
    game::map::position::{Position, XGame, YGame},
    sprites::sprite_manager::SpriteManager,
};

#[allow(dead_code)]
#[derive(Clone)]
pub struct Creature {
    pub sprites: SpriteManager,
    pub health: u8,
    pub destroyed: bool,
    pub pos: Position,
    w: XGame,
    h: YGame,
}

#[allow(dead_code)]
impl Creature {
    pub fn new() -> Self {
        unimplemented!();
    }
}

impl Collidable for Creature {
    fn get_hitbox(&self) -> Hitbox {
        hbox_from(self.pos, self.w, self.h)
    }

    fn collision_type(&self) -> CollisionType {
        CollisionType::CreatureC
    }

    #[allow(unused_variables)]
    fn on_collision(&mut self, collider: CollisionType, direction: Side) {}
}
