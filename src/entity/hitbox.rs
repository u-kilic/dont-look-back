use crate::{XGame, YGame};

#[allow(dead_code)]
#[derive(Clone, Copy)]
pub struct Hitbox {
    x_min: XGame, // left-most edge
    y_min: YGame, // edge below
    x_max: XGame, // right-most edge
    y_max: YGame, // edge above
}

//TODO: once movement gets implemented, edit collision checkers to check before the collision? or fix after?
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

    fn collision_from_left(self: &Hitbox, h: &Hitbox) -> bool {
        self.x_max >= h.x_min && // self is to the left of h
        self.x_min < h.x_max &&
        (self.y_max > h.y_min || // at least some overlap in y-axis
        self.y_min < h.y_max)
    }

    fn collision_from_right(self: &Hitbox, h: &Hitbox) -> bool {
        // self is to the right of h, at least some overlap in y-axis
        self.x_max > h.x_min && // self is to the right of h
        self.x_min <= h.x_max && // maybe a +- 1 is needed?
        (self.y_max >= h.y_min || // at least some overlap in y-axis
        self.y_min <= h.y_max)
    }

    fn collision_from_above(self: &Hitbox, h: &Hitbox) -> bool {
        // self is above h, at least some overlap in x-axis
        (self.x_max <= h.x_min || self.x_min >= h.x_max)
            && self.y_max >= h.y_min
            && self.y_min < h.y_max
    }

    fn collision_from_below(self: &Hitbox, h: &Hitbox) -> bool {
        // self is below h, at least some overlap in x-axis
        (self.x_max <= h.x_min || self.x_min >= h.x_max)
            && self.y_max <= h.y_min
            && self.y_min > h.y_max
    }

    fn collides_with(self: &Hitbox, h: &Hitbox) -> bool {
        self.collision_from_below(h)
            || self.collision_from_above(h)
            || self.collision_from_left(h)
            || self.collision_from_right(h)
    }

    fn collision_from(self: &Hitbox, h: &Hitbox) -> Option<Side> {
        if self.collision_from_below(h) {
            return Some(Side::Down);
        } else if self.collision_from_above(h) {
            return Some(Side::Up);
        } else if self.collision_from_left(h) {
            return Some(Side::Left);
        } else if self.collision_from_right(h) {
            return Some(Side::Right);
        } else {
            return None;
        }
    }

    fn move_hitbox(self: &mut Hitbox, x_offset: XGame, y_offset: YGame) {
        self.x_max += x_offset;
        self.x_min += x_offset;
        self.y_max += y_offset;
        self.y_min += y_offset;
    }
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
pub enum Side {
    Left,
    Right,
    Up,
    Down,
}

impl Side {
    fn reverse(self) -> Side {
        match self {
            Self::Down => return Self::Up,
            Self::Up => return Self::Down,
            Self::Left => return Self::Right,
            Self::Right => return Self::Left,
        }
    }
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
pub enum CollisionType {
    TileC,
    CreatureC,
    PlayerC,
    ProjectileC,
}

// Trying to connect the outer entity with its hitbox
// Could this be done in a better way?
#[allow(dead_code)]
pub trait Collidable {
    fn get_hitbox(&self) -> &Hitbox;
    fn get_hitbox_mut(&mut self) -> &mut Hitbox;
    fn collision_type(&self) -> CollisionType;
    fn on_collision(&mut self, collider: CollisionType, direction: Side);
    //TODO: this should eventually be based on a mover's vx, vy
    fn is_moving(&self) -> bool;
}

struct CollisionData {
    subject_index: usize,
    direction: Side,
    other: CollisionType,
}

fn check_collision(
    c1: &Box<dyn Collidable>,
    i1: usize,
    c2: &Box<dyn Collidable>,
    i2: usize,
) -> Option<(CollisionData, CollisionData)> {
    match c1.get_hitbox().collision_from(c2.get_hitbox()) {
        Some(x) => {
            return Some((
                CollisionData {
                    subject_index: i1,
                    direction: x,
                    other: c2.collision_type(),
                },
                CollisionData {
                    subject_index: i2,
                    direction: x.reverse(),
                    other: c1.collision_type(),
                },
            ));
        }
        None => return None,
    }
}

// written with the expectation that items that don't move can't cause a collision, only be collided into.
// movers gives the index of the entities that will then be checked against all entities in general.
fn check_collisions(movers: &[usize], entities: &[Box<dyn Collidable>]) -> Vec<CollisionData> {
    let mut collisions: Vec<CollisionData> = Vec::new();
    for i1 in movers.iter() {
        let i1: usize = *i1;
        let c1: &Box<dyn Collidable> = entities.get(i1).expect(
            "Vec couldn't find its own index? Vec must've changed before operation somehow",
        );
        for (i2, c2) in entities.iter().enumerate() {
            // an entity can't collide with itself
            if i1 == i2 {
                continue;
            }
            // this is a collision that has been tested before
            if c2.is_moving() && i2 < i1 {
                continue;
            }
            match check_collision(c1, i1, c2, i2) {
                Some((x1, x2)) => {
                    collisions.push(x1);
                    collisions.push(x2);
                }
                None => {}
            }
        }
    }
    collisions
}

fn apply_collision_effects(
    entities: &mut Vec<Box<dyn Collidable>>,
    collisions: Vec<CollisionData>,
) {
    for c in collisions {
        entities
            .get_mut(c.subject_index)
            .expect("Vec couldn't find its own index? Vec must've changed before operation somehow")
            .on_collision(c.other, c.direction);
    }
}

#[allow(dead_code)]
fn collect_and_resolve_collisions(entities: &mut Vec<Box<dyn Collidable>>) {
    let collidables_as_slice: &[Box<dyn Collidable>] = entities.as_slice();
    let mut movers: Vec<usize> = Vec::new(); // the index of each moving entity in all_collidables
    for (i, c) in collidables_as_slice.iter().enumerate() {
        if c.is_moving() {
            movers.push(i);
        }
    }

    let collisions: Vec<CollisionData> = check_collisions(movers.as_slice(), collidables_as_slice);
    apply_collision_effects(entities, collisions);
}
