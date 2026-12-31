use ggez::{
    Context, GameResult,
    glam::Vec2,
    graphics::{self, Canvas, Color, DrawParam, Text},
};

use crate::{
    game::map::position::RelativePosition,
    menu::menu_elements::{COL_TEXT, to_absolute},
};

use super::menu_elements::RelativeRect;

pub const SIZE_TITLE: f32 = 100.0;
pub const SIZE_SUB_TITLE: f32 = 70.0;
pub const SIZE_SUB_SUB_TITLE: f32 = 40.0;
pub const SIZE_TEXT: f32 = 22.0;

pub struct MenuText {
    pub content: String,
    pub position: RelativeRect,
    pub color: Color,
    pub scale: f32,
}

impl MenuText {
    ///default Text in COL_TEXT and SIZE_TEXT, if default not wanted use new_col_size
    pub fn new(content: &str, position: RelativeRect) -> Self {
        Self {
            content: content.to_string(),
            position,
            color: COL_TEXT,
            scale: SIZE_TEXT,
        }
    }

    pub fn new_col_scale(content: &str, position: RelativeRect, color: Color, scale: f32) -> Self {
        Self {
            content: content.to_string(),
            position,
            color,
            scale,
        }
    }

    pub fn draw(&self, ctx: &mut Context, canvas: &mut Canvas) -> GameResult {
        ctx.gfx.add_font(
            "Pixel font",
            graphics::FontData::from_path(ctx, "/Pix3l.ttf")?,
        );

        let rect = self.position.to_absolute(ctx);

        canvas.draw(
            Text::new(&self.content)
                .set_font("Pixel font")
                .set_scale(self.scale),
            DrawParam::default()
                .dest(Vec2::new(rect.x + rect.w / 2.0, rect.y + rect.h / 2.0))
                .offset(Vec2::new(0.5, 0.5))
                .color(self.color),
        );

        Ok(())
    }
}

#[allow(dead_code)]
pub fn draw_text(
    ctx: &Context,
    canvas: &mut Canvas,
    text: &str,
    position: RelativePosition,
    size: f32,
    color: Color,
) {
    let text = graphics::Text::new(graphics::TextFragment::new(text).scale(size));

    canvas.draw(
        &text,
        graphics::DrawParam::default()
            .dest(to_absolute(ctx, position))
            .offset([0.5, 0.5])
            .color(color),
    );
}
