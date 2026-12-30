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

pub struct MenuText {
    pub content: String,
    pub position: RelativeRect,
    pub color: Color,
}

impl MenuText {
    pub fn new(content: &str, position: RelativeRect) -> Self {
        Self {
            content: content.to_string(),
            position,
            color: COL_TEXT,
        }
    }

    pub fn new_with_col(content: &str, position: RelativeRect, color: Color) -> Self {
        Self {
            content: content.to_string(),
            position,
            color,
        }
    }

    pub fn draw(&self, ctx: &Context, canvas: &mut Canvas) -> GameResult {
        let rect = self.position.to_absolute(ctx);

        let text = Text::new(&self.content);

        canvas.draw(
            &text,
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
