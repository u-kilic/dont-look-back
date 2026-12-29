use crate::{
    entity::{
        hitbox::Side,
        hitbox::{Collidable, CollisionType, Hitbox},
        movement::MovementProperties,
    },
    game::map::position::Position,
    sprites::sprite_manager::SpriteManager,
};

pub enum CreatureType {
    Orpheus,
    Eurydice,
    Ghost,
    Snake,
}

#[allow(dead_code)]
pub struct Creature {
    pub position: Position,
    pub mov: MovementProperties,
    pub kind: CreatureType,
    pub sprites: SpriteManager,
    pub hitbox: Hitbox,
    pub health: u8,
}

#[allow(dead_code)]
impl Creature {
    pub fn new() -> Self {
        unimplemented!();
    }
}

impl Collidable for Creature {
    fn get_hitbox(&self) -> &Hitbox {
        &self.hitbox
    }

    fn get_hitbox_mut(&mut self) -> &mut Hitbox {
        &mut self.hitbox
    }

    fn collision_type(&self) -> CollisionType {
        CollisionType::CreatureC
    }

    #[allow(unused_variables)]
    fn on_collision(&mut self, collider: CollisionType, direction: Side) {}

    fn is_moving(&self) -> bool {
        true
    }
}
