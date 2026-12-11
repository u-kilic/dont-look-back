use super::key_bindings::load_bindings;

use ggez::Context;
use ggez::input::keyboard::KeyCode;
use serde::{Deserialize, Serialize};

//idk if I need all that stuff, have to learn what it actually does
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
//items get indexed 0.. n
#[repr(u32)]
//Actions have to be exactly the same as in the ron file and the default() in key_bindings.rs
pub enum Action {
    Jump,
    Left,
    Right,
    Crouch,
    Shoot,
    LookBack,
    Pause,
}

// impl Default for InputManager {
//     fn default() -> Self {
//         InputManager {
//             bindings: Vec<(KeyCode, Action)>, //maybe gonna switch to a FXHashMap to solve the problem with duplicate key assignment
//             current_actions: ActionMask,      //all actions that are pressed or released this frame
//             previous_actions: ActionMask,     //all actions thtat are pressed or released the last frame
//             latched_actions: ActionMask, //all actions that have been pressed or not BEFORE the update function so no keystroke gets lost
//         }
//     }
// }

//32 actions possible, each action has a certain position in a u32 binary
//0 is action released and 1 is action pressed, so you get all active actions fast and with no heap allocation
//seperates the keyboard input from the actions, and aims to register every keystroke, apparently ggez could drop some
#[derive(Default, Clone, Copy)]
struct ActionMask {
    action_bits: u32,
}

impl ActionMask {
    const fn bits(action: Action) -> u32 {
        1 << (action as u32)
    }

    fn is_set(&self, action: Action) -> bool {
        self.action_bits & Self::bits(action) != 0
    }

    fn set(&mut self, action: Action) {
        self.action_bits |= Self::bits(action);
    }

    fn remove(&mut self, action: Action) {
        self.action_bits &= !Self::bits(action);
    }
}

#[derive(Default)]
pub struct InputManager {
    bindings: Vec<(KeyCode, Action)>, //maybe gonna switch to a FXHashMap to solve the problem with duplicate key assignment
    current_actions: ActionMask,      //all actions that are pressed or released this frame
    previous_actions: ActionMask,     //all actions thtat are pressed or released the last frame
    latched_actions: ActionMask, //all actions that have been pressed or not BEFORE the update function so no keystroke gets lost
}

impl InputManager {
    pub fn new(ctx: &Context) -> Self {
        //mut to change key bindings in the future
        let bindings = load_bindings(ctx);
        Self {
            bindings,
            current_actions: ActionMask::default(),
            previous_actions: ActionMask::default(),
            latched_actions: ActionMask::default(),
        }
    }

    //gets called in main, sets pressed actions to 1 in the bitmask
    pub fn handle_key_down(&mut self, keycode: KeyCode) {
        if let Some(action) = self.get_action_to_key(keycode) {
            //update actionsmasks
            self.current_actions.set(action);
            self.latched_actions.set(action);
        } else {
            println!("hör auf mich zu drücken");
        }
    }

    //gets called in main, sets released actions to 0 in the bit mask
    pub fn handle_key_up(&mut self, keycode: KeyCode) {
        if let Some(action) = self.get_action_to_key(keycode) {
            self.current_actions.remove(action);
        } else {
            println!("warum lässt du mich los du frechdachs, bin ich dir etwa nicht wichtig?");
        }
    }

    //stays true as long as the key is held
    pub fn is_down(&self, action: Action) -> bool {
        //reads actions from the bitmasks
        self.current_actions.is_set(action) || self.latched_actions.is_set(action)
    }

    //checks if a key is pressed again
    pub fn is_just_pressed(&self, action: Action) -> bool {
        //was the action pressed this frame and wasnt pressed the frame before
        self.latched_actions.is_set(action) && !self.previous_actions.is_set(action)
    }

    #[allow(dead_code)]
    //maybe for a bow for example
    pub fn is_just_released(&self, action: Action) -> bool {
        self.previous_actions.is_set(action) && !self.current_actions.is_set(action)
    }

    //has to be called at the end of the update function!!!
    pub fn end_update(&mut self) {
        //reset input
        self.previous_actions = self.current_actions;
        self.latched_actions = ActionMask::default();
    }

    //when focus gets lost
    pub fn clear(&mut self) {
        self.current_actions = ActionMask::default();
        self.previous_actions = ActionMask::default();
        self.latched_actions = ActionMask::default();
    }

    fn get_action_to_key(&self, keycode: KeyCode) -> Option<Action> {
        for element in &self.bindings {
            if element.0 == keycode {
                return Some(element.1);
            }
        }
        None
    }
}
