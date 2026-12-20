use crate::entity::hitbox::Side;

#[allow(dead_code)]
pub trait Mover {
    // creatures/player/projectiles that can move left or right
    fn move_side(side: Side);
}

#[allow(dead_code)]
pub trait JumpFall {
    fn jump(); // just the initial launching self off the ground with accelaration
    fn fall(); // update every frame while midair, technically covers rising up too, maybe change name
}
