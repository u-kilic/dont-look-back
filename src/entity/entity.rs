use crate::{XGame, YGame};

# [allow(dead_code)]
#[derive(Clone, Copy)]
pub struct Hitbox {
    x_min: XGame, // left-most edge
    y_min: YGame, // edge below
    x_max: XGame, // right-most edge
    y_max: YGame, // edge above
}

# [allow(dead_code)]
impl Hitbox {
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
        (self.x_max <= h.x_min ||
        self.x_min >= h.x_max) &&
        self.y_max >= h.y_min &&
        self.y_min < h.y_max
    }

    fn collision_down(self: &Hitbox, h: &Hitbox) -> bool {
        // self is below h, at least some overlap in x-axis
        (self.x_max <= h.x_min  ||
        self.x_min >= h.x_max)  &&
        self.y_max <= h.y_min  &&
        self.y_min > h.y_max
    }

    fn collides_with(self: &Hitbox, h: &Hitbox) -> bool {
        self.collision_down(h)
        || self.collision_left(h)
        || self.collision_right(h)
        || self.collision_right(h)
    }
}

# [allow(dead_code)]
pub trait Mover {
    // creatures/player/projectiles that can move left or right
    fn move_side(side: Side);
}

# [allow(dead_code)]
pub enum Side {
    Left,
    Right,
}

# [allow(dead_code)]
pub trait JumpFall {
    // creatures that don't have this are fliers, unaffected by gravity
    fn jump(); // just the initial launching self off the ground with accelaration
    fn fall(); // update every frame while midair, technically covers rising up too, maybe change name
}
