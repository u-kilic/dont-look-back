use ggez::{
    Context, GameResult,
    graphics::{Canvas, DrawMode, DrawParam, Mesh},
    winit::keyboard::Key,
};

use crate::menu::{
    menu_elements::{COL_BUTTON, COL_BUTTON_HOVER, COL_BUTTON_SHADOW},
    text::MenuText,
};

use super::action::BtnAction;
use super::menu_elements::RelativeRect;

#[derive(Clone)]
pub struct Button {
    pub text: String,
    pub position_rect: RelativeRect,

    pub action: BtnAction,
    pub associated_key: Key,

    hovered: bool,
    hover_progress: f32,
}

impl Button {
    pub fn new(
        text: &str,
        position_rect: RelativeRect,
        action: BtnAction,
        associated_key: Key,
    ) -> Self {
        Self {
            text: text.to_string(),
            position_rect,
            action,
            associated_key,
            hovered: false,
            hover_progress: 0.0,
        }
    }

    // Returns the button action if clicked
    pub fn click(&self) -> Option<BtnAction> {
        if self.hovered {
            Some(self.action.clone())
        } else {
            None
        }
    }

    // Checks whether the mouse is inside the button
    pub fn update(&mut self, ctx: &Context) {
        let dtime_frame = ctx.time.delta().as_secs_f32();
        let rect = self.position_rect.to_absolute(ctx);
        let mouse = ctx.mouse.position();

        self.hovered = rect.contains(mouse);

        let target = if self.hovered { 1.0 } else { 0.0 };

        // Smoothly approach the target
        let speed = 24.0;
        self.hover_progress += (target - self.hover_progress) * (speed * dtime_frame).min(1.0);
    }

    pub fn draw(&self, ctx: &mut Context, canvas: &mut Canvas) -> GameResult {
        let rect_translated = self.position_rect.translate(ctx, -0.008, 0.008);
        let normal_rect = self.position_rect;

        let animated_rect = RelativeRect {
            x: normal_rect.x + (rect_translated.x - normal_rect.x) * self.hover_progress,
            y: normal_rect.y + (rect_translated.y - normal_rect.y) * self.hover_progress,
            width: normal_rect.width,
            height: normal_rect.height,
        };

        let rect_shadow = rect_translated.to_absolute(ctx);
        let rect_hover = animated_rect.to_absolute(ctx);

        // Different colors for normal and hovered state
        let color = if self.hovered {
            COL_BUTTON_HOVER
        } else {
            COL_BUTTON
        };

        // Button background
        let button_shadow =
            Mesh::new_rectangle(ctx, DrawMode::fill(), rect_shadow, COL_BUTTON_SHADOW)?;
        let button = Mesh::new_rectangle(ctx, DrawMode::fill(), rect_hover, color)?;

        canvas.draw(&button_shadow, DrawParam::default());
        canvas.draw(&button, DrawParam::default());

        // Button text
        let button_text = MenuText::new(&self.text, animated_rect.to_decenterd_rel_position());
        button_text.draw(ctx, canvas)?;

        Ok(())
    }
}
