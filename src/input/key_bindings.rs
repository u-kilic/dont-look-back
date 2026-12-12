use crate::input::input_manager::Action;
use ggez::Context;
use ggez::input::keyboard::KeyCode;
use ggez::winit::keyboard::KeyCode::{
    ArrowDown, ArrowLeft, ArrowRight, ControlLeft, KeyL, KeyP, Space,
};

#[allow(clippy::collapsible_if)] //noe fix this
pub fn load_bindings(ctx: &Context) -> Vec<(KeyCode, Action)> {
    //this is horrible code and error handling, I'm gonna fix this next time, doesnt run anyway
    //maybe I have to put it into resources or another folder
    if let Ok(ron_text) = ctx.fs.read_to_string("/key_bindings.ron") {
        if let Ok(bindings) = ron::from_str(&ron_text) {
            return bindings;
        }
    }
    println!("Error reading key_bindings.ron");
    default_bindings()
}

fn default_bindings() -> Vec<(KeyCode, Action)> {
    let bindings: Vec<(KeyCode, Action)> = vec![
        (Space, Action::Jump),
        (ArrowLeft, Action::Left),
        (ArrowRight, Action::Right),
        (ArrowDown, Action::Crouch),
        (ControlLeft, Action::Shoot),
        (KeyL, Action::LookBack),
        (KeyP, Action::Pause),
    ];

    println!("Defaults loaded");
    bindings
}
