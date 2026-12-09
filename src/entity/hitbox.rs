use std::cmp::min;

use crate::{
    XGame, YGame, entity::{creature::Creature, hitbox::CollisionType::TileC, movement::Side, player::Player, projectile::Projectile},
};

#[allow(dead_code)]
#[derive(Clone, Copy)]
pub struct Hitbox {
    x_min: XGame, // left-most edge
    y_min: YGame, // edge below
    x_max: XGame, // right-most edge
    y_max: YGame, // edge above
}

#[allow(dead_code)]
impl Hitbox {
    pub fn new(x_min: XGame, x_max: XGame, y_min: YGame, y_max: YGame) -> Self {
        Hitbox {
            x_min,
            y_min,
            x_max,
            y_max,
        }
    }

    fn collision_left(self: &Hitbox, h: &Hitbox) -> bool {
        self.x_max >= h.x_min && // self is to the left of h
        self.x_min < h.x_max &&
        (self.y_max > h.y_min || // at least some overlap in y-axis
        self.y_min < h.y_max)
    }

    fn collision_right(self: &Hitbox, h: &Hitbox) -> bool {
        // self is to the right of h, at least some overlap in y-axis
        self.x_max > h.x_min && // self is to the right of h
        self.x_min <= h.x_max && // maybe a +- 1 is needed?
        (self.y_max >= h.y_min || // at least some overlap in y-axis
        self.y_min <= h.y_max)
    }

    fn collision_up(self: &Hitbox, h: &Hitbox) -> bool {
        // self is above h, at least some overlap in x-axis
        (self.x_max <= h.x_min || self.x_min >= h.x_max)
            && self.y_max >= h.y_min
            && self.y_min < h.y_max
    }

    fn collision_down(self: &Hitbox, h: &Hitbox) -> bool {
        // self is below h, at least some overlap in x-axis
        (self.x_max <= h.x_min || self.x_min >= h.x_max)
            && self.y_max <= h.y_min
            && self.y_min > h.y_max
    }

    fn collides_with(self: &Hitbox, h: &Hitbox) -> bool {
        self.collision_down(h)
            || self.collision_up(h)
            || self.collision_left(h)
            || self.collision_right(h)
    }

    fn move_hitbox(self: &mut Hitbox, x_offset: XGame, y_offset: YGame) {
        self.x_max += x_offset;
        self.x_min += x_offset;
        self.y_max += y_offset;
        self.y_min += y_offset;
    }
}

#[allow(dead_code)]
enum CollisionType {
    TileC,
    CreatureC,
    PlayerC,
    ProjectileC,
}

// Trying to connect the outer entity with its hitbox
// Could this be done in a better way?
#[allow(dead_code)]
trait Collidable {
    fn get_hitbox(self) -> Hitbox;
    fn get_hitbox_mut(&mut self) -> &mut Hitbox;
    fn collision_type(self) -> CollisionType;
    fn on_collision(&mut self, collider: CollisionType, direction: Side); // will use pattern matching to apply effect, might want to use a struct with more detail instead for collisionType
}

impl Collidable for Creature {
    fn get_hitbox(self) -> Hitbox {
        self.hitbox
    }

    fn get_hitbox_mut(&mut self) -> &mut Hitbox {
        &mut self.hitbox
    }

    fn collision_type(self) -> CollisionType {
        CollisionType::CreatureC
    }

    #[allow(unused_variables)]
    fn on_collision(&mut self, collider: CollisionType, direction: Side) {

    }
}

impl Collidable for Player {
    fn get_hitbox(self) -> Hitbox {
        self.hitbox
    }

    fn get_hitbox_mut(&mut self) -> &mut Hitbox {
        &mut self.hitbox
    }

    fn collision_type(self) -> CollisionType {
        CollisionType::PlayerC
    }

    #[allow(unused_variables)]
    fn on_collision(&mut self, collider: CollisionType, direction: Side) {
        match collider {
            CollisionType::TileC => {
                match direction {
                    Side::Down => {
                        self.vy = self.vy.min(0.0);
                    }
                    Side::Up => {
                        self.vy = self.vy.max(0.0);
                    }
                    Side::Left => {
                        self.vx = self.vx.min(0.0);
                    }
                    Side::Right => {
                        self.vx = self.vx.max(0.0);
                    }
                }
            },
            _ => {}
        }
    }
}

impl Collidable for Projectile {
    fn get_hitbox(self) -> Hitbox {
        self.hitbox
    }

    fn get_hitbox_mut(&mut self) -> &mut Hitbox {
        &mut self.hitbox
    }

    fn collision_type(self) -> CollisionType {
        CollisionType::ProjectileC
    }

    #[allow(unused_variables)]
    fn on_collision(&mut self, collider: CollisionType, direction: Side) {}
}