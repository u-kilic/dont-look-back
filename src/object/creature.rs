pub struct Creature {
    pub sprites:SpriteManager,
    pub hitbox:Hitbox,
    pub health:u8
}

pub trait JumpFall { // creatures that don't have this are considered fliers, are unaffected by gravity
    fn jump(); // just the initial launching self off the ground with accelaration
    fn fall(); // update every frame while midair, technically covers rising up too, maybe change name
}