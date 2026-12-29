use ggez::Context;

use crate::
    entity::{hitbox::{Hitbox, Side}, item::Item}
;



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

// These don't require my "optimizations" at all since you're comparing different lists with defined object types
pub fn check_collisions<T1: Collidable, T2: Collidable>(
    l1: &[T1],
    l2: &[T2],
) -> (Vec<CollisionData>, Vec<CollisionData>) {
    let mut collisions1: Vec<CollisionData> = Vec::new();
    let mut collisions2: Vec<CollisionData> = Vec::new();
    for (i1, c1) in l1.iter().enumerate() {
        for (i2, c2) in l2.iter().enumerate() {
            if let Some((x1, x2)) = check_collision(c1, i1, c2, i2) {
                collisions1.push(x1);
                collisions2.push(x2);
            }
        }
    }
    (collisions1, collisions2)
}

// Collisions of creatures X creatures, for example
pub fn check_collisions_same_list<T: Collidable>(v: &[T]) -> Vec<CollisionData> {
    let mut collisions: Vec<CollisionData> = Vec::new();
    for (i1, c1) in v.iter().enumerate() {
        for (i2, c2) in v.iter().enumerate().skip(i1 + 1) {
            if let Some((x1, x2)) = check_collision(c1, i1, c2, i2) {
                collisions.push(x1);
                collisions.push(x2);
            }
        }
    }
    collisions
}

pub fn apply_collision_effects(entities: &mut [impl Collidable], collisions: &Vec<CollisionData>) {
    for c in collisions {
        let e = entities.get_mut(c.subject_index).expect(
            "Vec couldn't find its own index? Vec must've changed before operation somehow",
        );
        e.on_collision(c.collided_with, c.direction);
    }
}

#[allow(dead_code)]
pub fn collect_and_resolve_collisions(
    collidables1: &mut [impl Collidable],
    collidables2: &mut [impl Collidable],
) -> (Vec<CollisionData>, Vec<CollisionData>) {
    let (collisions1, collisions2) = check_collisions(collidables1, collidables2);
    apply_collision_effects(collidables1, &collisions1);
    apply_collision_effects(collidables2, &collisions2);
    (collisions1, collisions2)
}

#[allow(dead_code)]
pub fn collect_and_resolve_collisions_same_list(
    collidables: &mut [impl Collidable],
    _ctx: &mut Context,
) -> Vec<CollisionData> {
    let collisions: Vec<CollisionData> = check_collisions_same_list(collidables);
    apply_collision_effects(collidables, &collisions);
    collisions
}
