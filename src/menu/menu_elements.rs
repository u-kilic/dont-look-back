use ggez::{
    Context,
    glam::Vec2,
    graphics::{Color, Rect},
};

use crate::game::map::position::RelativePosition;
//use font8x8::{BASIC_FONTS, UnicodeFonts};

#[allow(dead_code)]
pub struct Button {
    text: String,
    bounds: Rect,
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

#[derive(Clone, Copy)]
pub struct RelativeRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl RelativeRect {
    pub fn to_absolute(self, ctx: &Context) -> Rect {
        let (w, h) = ctx.gfx.drawable_size();

        Rect::new(self.x * w, self.y * h, self.width * w, self.height * h)
    }

    pub fn center(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x: x - width / 2.0,
            y: y - height / 2.0,
            width,
            height,
        }
    }
}

pub fn to_absolute(ctx: &Context, position: RelativePosition) -> Vec2 {
    let (width, height) = ctx.gfx.drawable_size();

    Vec2::new(width * position.x(), height * position.y())
}
