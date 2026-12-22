use ggez::graphics::{self, Canvas, Color};

use crate::game::map::position::Position;
//use font8x8::{BASIC_FONTS, UnicodeFonts};

#[allow(dead_code)]
pub struct Button {
    text: String,
    width: u64, // these should be relative to the screen size, but that means we need to come up with an abstract screen size to map the real screen size over to.
    length: u64,
    x: u64,
    y: u64,
}

#[allow(dead_code)]
pub const COL_BG_MENU: Color = Color::new(0.325, 0.259, 0.471, 1.0);
#[allow(dead_code)]
pub const COL_TITEL: Color = Color::new(0.965, 0.902, 0.988, 1.0);
#[allow(dead_code)]
pub const COL_TEXT: Color = Color::new(0.965, 0.902, 0.988, 1.0);
#[allow(dead_code)]
pub const COL_BUTTON: Color = Color::new(0.969, 0.741, 0.949, 1.0);
#[allow(dead_code)]
pub const COL_BUTTON_HOVER: Color = Color::new(0.969, 0.741, 0.949, 1.0);

#[allow(dead_code)]
pub fn draw_text(canvas: &mut Canvas, text: &str, position: Position, size: f32, color: Color) {
    let text = graphics::Text::new(graphics::TextFragment::new(text).scale(size));

    canvas.draw(
        &text,
        graphics::DrawParam::default()
            .dest(position.pos_arr())
            .offset([0.5, 0.5])
            .color(color),
    );
}
