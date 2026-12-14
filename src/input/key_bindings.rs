use crate::input::input_manager::Action;
use ggez::input::keyboard::KeyCode;
use ggez::input::keyboard::KeyCode::{
    ArrowDown, ArrowLeft, ArrowRight, ControlLeft, KeyL, KeyP, Space,
};
use std::fs;

#[allow(clippy::collapsible_if)] //noe fix this
pub fn load_bindings(path: &str) -> Vec<(KeyCode, Action)> {
    //maybe I have to put it into resources or another folder
    if let Ok(ron_text) = fs::read_to_string(path)
        && let Ok(bindings) = ron::from_str(&ron_text)
    {
        return bindings;
    }
    println!("Error reading key_bindings.ron");
    default_bindings()
}

fn default_bindings() -> Vec<(KeyCode, Action)> {
    println!("Key Binding Defaults loaded");

    vec![
        (Space, Action::Jump),
        (ArrowLeft, Action::Left),
        (ArrowRight, Action::Right),
        (ArrowDown, Action::Crouch),
        (ControlLeft, Action::Shoot),
        (KeyL, Action::LookBack),
        (KeyP, Action::Pause),
    ]
}
