use crate::{
    entity::item::Item,
    game::map::position::{XGame, YGame},
};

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

    fn collides_with(self: &Hitbox, h: &Hitbox) -> bool {
        self.x_min < h.x_max && self.x_max > h.x_min && self.y_min < h.y_max && self.y_max > h.y_min
    }

    fn collision_from(self: &Hitbox, h: &Hitbox) -> Option<Side> {
        if !self.collides_with(h) {
            return None;
        } else {
            let a: [(Side, f32); 4] = [
                (Side::Left, self.x_max - h.x_min),
                (Side::Right, h.x_max - self.x_min),
                (Side::Up, self.y_max - h.y_min),
                (Side::Down, h.y_max - self.y_min),
            ];
            a.into_iter().min_by(|a, b| a.1.total_cmp(&b.1)); // returns the Side with the lowest distance from the "surface"
        }
        None
    }

    pub fn move_hitbox(self: &mut Hitbox, x_offset: XGame, y_offset: YGame) {
        self.x_max += x_offset;
        self.x_min += x_offset;
        self.y_max += y_offset;
        self.y_min += y_offset;
    }
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
    Up,
    Down,
}

impl Side {
    fn reverse(self) -> Side {
        match self {
            Self::Down => Self::Up,
            Self::Up => Self::Down,
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CollisionType {
    TileC(f32), // (f32) either XGame or YGame, I could make it a union but eh
    CreatureC,
    PlayerC,
    ProjectileC,
    ItemC(Item),
    WinboxC,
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

#[derive(Clone, Copy)]
pub struct CollisionData {
    pub subject_index: usize,
    pub direction: Side,
    pub collided_with: CollisionType,
}

fn check_collision(
    c1: &dyn Collidable,
    i1: usize,
    c2: &dyn Collidable,
    i2: usize,
) -> Option<(CollisionData, CollisionData)> {
    let main_side = c1.get_hitbox().collision_from(c2.get_hitbox())?;
    Some((
        CollisionData {
            subject_index: i1,
            direction: main_side,
            collided_with: c2.collision_type(),
        },
        CollisionData {
            subject_index: i2,
            direction: main_side.reverse(),
            collided_with: c1.collision_type(),
        },
    ))
}

// written with the expectation that entities that don't move can't cause a collision, only be collided into.
// movers gives the index of the entities that will then be checked against all entities in general.
fn check_collisions(movers: &[usize], entities: &[Box<dyn Collidable>]) -> Vec<CollisionData> {
    let mut collisions: Vec<CollisionData> = Vec::new();
    for i1 in movers.iter() {
        let i1: usize = *i1;
        let c1: &dyn Collidable = entities
            .get(i1)
            .expect("Vec couldn't find its own index? Vec must've changed before operation somehow")
            .as_ref();
        for (i2, c2) in entities.iter().enumerate() {
            let c2: &dyn Collidable = c2.as_ref();
            // an entity can't collide with itself
            if i1 == i2 {
                continue;
            }
            // this is a collision that has been tested before
            if c2.is_moving() && i2 < i1 {
                continue;
            }
            if let Some((x1, x2)) = check_collision(c1, i1, c2, i2) {
                collisions.push(x1);
                collisions.push(x2);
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
            .on_collision(c.collided_with, c.direction);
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
