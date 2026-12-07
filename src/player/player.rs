use crate::entity::creature::Creature;

# [allow(dead_code)]
pub struct Player {
    creature: Creature, // they basically use the same stuff soo?
                        //the rest either requires further design or depends on other people's choices (keybinds etc.)
}

impl Player {
    pub fn new() -> Self {
        let cr = Creature::new();
        Player { creature: cr }
    }
}
