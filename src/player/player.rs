use crate::object::creature::Creature;

pub struct Player {
    creature: Creature, // they basically use the same stuff soo?
                        //the rest either requires further design or depends on other people's choices (keybinds etc.)
}

impl Player {
    pub fn new() {
        Creature::new();
        unimplemented!()
    }
}
