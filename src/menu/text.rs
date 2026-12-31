use ggez::{
    Context, GameResult,
    glam::Vec2,
    graphics::{self, Canvas, Color, DrawParam, Text},
};

use crate::{game::map::position::RelativePosition, menu::menu_elements::COL_TEXT};

pub const SIZE_TITLE: f32 = 100.0;
pub const SIZE_SUB_TITLE: f32 = 70.0;
pub const SIZE_SUB_SUB_TITLE: f32 = 40.0;
pub const SIZE_TEXT: f32 = 22.0;

fn get_ui_scale(ctx: &Context) -> f32 {
    let (width, height) = ctx.gfx.drawable_size();

    let scale_x = width / 1280.0;
    let scale_y = height / 720.0;

    scale_x.min(scale_y) //so it doesn't scale the text if you only change the window width for example
}

pub struct MenuText {
    pub content: String,
    pub position: RelativePosition,
    pub color: Color,
    pub scale: f32,
}

impl MenuText {
    ///default Text in COL_TEXT and SIZE_TEXT, if default not wanted use new_col_size
    pub fn new(content: &str, position: RelativePosition) -> Self {
        Self {
            content: content.to_string(),
            position,
            color: COL_TEXT,
            scale: SIZE_TEXT,
        }
    }

    pub fn new_col_scale(
        content: &str,
        position: RelativePosition,
        color: Color,
        scale: f32,
    ) -> Self {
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

        let point = self.position.to_absolute(ctx);

        let window_multiplcator = get_ui_scale(ctx);
        let scaled_font_size = self.scale * window_multiplcator;

        canvas.draw(
            Text::new(&self.content)
                .set_font("Pixel font")
                .set_scale(scaled_font_size),
            DrawParam::default()
                .dest(point)
                .offset(Vec2::new(0.5, 0.5))
                .color(self.color),
        );

        Ok(())
    }
}
