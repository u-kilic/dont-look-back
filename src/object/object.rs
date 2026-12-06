use crate::{XGame, YGame};

pub struct Hitbox {
    x_min: XGame,
    x_max: XGame,
    y_min: YGame,
    y_max: YGame,
}

impl Hitbox {
    fn collision_left(h1: Hitbox, h2: Hitbox) -> bool {
        //TODO
        unimplemented!()
    }

    fn collision_right(h1: Hitbox, h2: Hitbox) -> bool {
        //TODO
        unimplemented!()
    }

    fn collision_up(h1: Hitbox, h2: Hitbox) -> bool {
        //TODO
        unimplemented!()
    }

    fn collision_down(h1: Hitbox, h2: Hitbox) -> bool {
        //TODO
        unimplemented!()
    }
}

pub trait Mover {
    // creatures/player/projectiles that can move left or right
    fn move_side(side: Side);
}

enum Side {
    Left,
    Right,
}

pub trait JumpFall {
    // creatures that don't have this are considered fliers, are unaffected by gravity
    fn jump(); // just the initial launching self off the ground with accelaration
    fn fall(); // update every frame while midair, technically covers rising up too, maybe change name
}
