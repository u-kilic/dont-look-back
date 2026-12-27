






use ggez::{
    Context, GameResult,
    glam::Vec2,
    graphics::{Canvas, Color, DrawMode, DrawParam, Mesh, Text},
};

use crate::menu::menu_elements::{COL_BUTTON, COL_BUTTON_HOVER};

use super::action::BtnAction;
use super::menu_elements::RelativeRect;

pub struct Button {
    pub text: String,
    pub position_rect: RelativeRect,
    pub action: BtnAction,

    hovered: bool,
}

impl Button {
    pub fn new(text: &str, position_rect: RelativeRect, action: BtnAction) -> Self {
        Self {
            text: text.to_string(),
            position_rect,
            action,
            hovered: false,
        }
    }

    // Checks whether the mouse is inside the button
    pub fn update(&mut self, ctx: &Context) {
        let rect = self.position_rect.to_absolute(ctx);
        let mouse = ctx.mouse.position();

        self.hovered = rect.contains(mouse);
    }

    // Returns the button action if clicked
    pub fn click(&self) -> Option<BtnAction> {
        if self.hovered {
            Some(self.action.clone())
        } else {
            None
        }
    }

    pub fn draw(&self, ctx: &mut Context, canvas: &mut Canvas) -> GameResult {
        let rect = self.position_rect.to_absolute(ctx);

        // Different colors for normal and hovered state.
        let color = if self.hovered {
            COL_BUTTON_HOVER
        } else {
            COL_BUTTON
        };

        // Button background.
        let button = Mesh::new_rectangle(ctx, DrawMode::fill(), rect, color)?;

        canvas.draw(&button, DrawParam::default());

        // Button text.
        let text = Text::new(&self.text);

        canvas.draw(
            &text,
            DrawParam::default()
                .dest(Vec2::new(rect.x + rect.w / 2.0, rect.y + rect.h / 2.0))
                .offset(Vec2::new(0.5, 0.5))
                .color(Color::WHITE),
        );

        Ok(())
    }
}
