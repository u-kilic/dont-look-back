use crate::{entity::hitbox::{Collidable, CollisionType, Hitbox}, game::map::position::{Position, YGame}, sprites::sprite_manager::{self, SpriteManager}};

const ITEM_FALL_SPEED:YGame = 40.0; // I presume this needs no accelaration or variety between items

#[allow(dead_code)]
pub struct Item {
    //sprite: SpriteManager
    hitbox: Hitbox,
    item_effect: fn(), //this gets triggered on player's end
    position: Position
}

impl Collidable for Item {
    fn get_hitbox(&self) -> &Hitbox {
        &self.hitbox
    }

    fn get_hitbox_mut(&mut self) -> &mut Hitbox {
        &mut self.hitbox
    }

    fn collision_type(&self) -> super::hitbox::CollisionType {
        CollisionType::ItemC // this needs to be expanded based on what item you get, either each item gets a different Enum value or the ItemC enum stores a function for its effect on the player
    }

    fn is_moving(&self) -> bool {
        true
    }

    fn on_collision(&mut self, collider: super::hitbox::CollisionType, direction: super::hitbox::Side) {
        
    }
}