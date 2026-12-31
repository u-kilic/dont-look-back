use ggez::{
    Context,
    glam::Vec2,
    graphics::{Color, Rect},
};

use crate::game::map::position::RelativePosition;
//use font8x8::{BASIC_FONTS, UnicodeFonts};

pub const COL_BG_MENU: Color = Color::new(0.118, 0.075, 0.086, 1.0);
pub const COL_BG_MENU_PAUSE: Color = Color::new(0.118, 0.075, 0.086, 0.95);
pub const COL_BG_MENU_GAME_OVER: Color = Color::new(0.484, 0.196, 0.212, 1.0);

#[allow(dead_code)]
pub const COL_TITEL_GREYISH: Color = Color::new(0.804, 0.804, 0.804, 1.0);
pub const COL_TITEL_REDISH: Color = Color::new(0.961, 0.275, 0.42, 1.0);

pub const COL_TEXT: Color = Color::new(0.89, 0.894, 0.859, 1.0);

pub const COL_BUTTON: Color = Color::new(0.434, 0.296, 0.375, 1.0);
pub const COL_BUTTON_HOVER: Color = Color::new(0.961, 0.275, 0.42, 1.0);
pub const COL_BUTTON_SHADOW: Color = Color::new(0.288, 0.153, 0.296, 1.0);

#[derive(Clone, Copy, PartialEq)]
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

    pub fn to_decenterd_rel_position(self) -> RelativePosition {
        RelativePosition::new(
            self.x + self.width / 2.0,
            self.y + self.height / 2.0,
        )
    }

    pub fn translate(self, ctx: &Context, dx: f32, dy: f32) -> Self {
        let (w, h) = ctx.gfx.drawable_size();

        Self {
            x: self.x + (dx / w * h),
            y: self.y + dy,
            width: self.width,
            height: self.height,
        }
    }
}

impl RelativePosition {

    pub fn to_absolute(self, ctx: &Context) -> Vec2 {
        let (width, height) = ctx.gfx.drawable_size();

        Vec2::new(width * self.x(), height * self.y())
    }

    pub fn translate(self, ctx: &Context, dx: f32, dy: f32) -> Self {
        let (window_width, window_height) = ctx.gfx.drawable_size();

        RelativePosition::new(
            self.x() + (dx / window_width * window_height), 
            self.y() + dy
        )
    }
}
