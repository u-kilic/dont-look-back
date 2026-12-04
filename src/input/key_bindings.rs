use ggez::input::keyboard::KeyCode;
use ggez::Context;
use ggez::winit::keyboard::KeyCode::{ArrowDown, ArrowLeft, ArrowRight, ControlLeft, KeyL, KeyP, Space};
use crate::input::input_manager::Action;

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
    let mut bindings: Vec<(KeyCode, Action)> = Vec::new();

    bindings.push((Space, Action::Jump));
    bindings.push((ArrowLeft, Action::Left));
    bindings.push((ArrowRight, Action::Right));
    bindings.push((ArrowDown, Action::Crouch));
    bindings.push((ControlLeft, Action::Shoot));
    bindings.push((KeyL, Action::LookBack));
    bindings.push((KeyP, Action::Pause));

    println!("Defaults loaded");
    bindings
}
