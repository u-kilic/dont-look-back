pub struct Hitbox {
    x_min:XGame,
    x_max:XGame,
    y_min:YGame,
    y_max:YGame,
}

impl Hitbox {
    fn collision_left(h1:Hitbox, h2:Hitbox) -> bool {
        //TODO
    }

    fn collision_right(h1:Hitbox, h2:Hitbox) -> bool {
        //TODO
    }

    fn collision_up(h1:Hitbox, h2:Hitbox) -> bool {
        //TODO
    }

    fn collision_down(h1:Hitbox, h2:Hitbox) -> bool {
        //TODO
    }
}

pub trait Mover { // creatures/player/projectiles that can move left or right
    fn move_side(side:Side);
}

enum Side {
    Left,
    Right
}