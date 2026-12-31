use ggez::graphics::{Canvas, Color, DrawMode, DrawParam, Mesh, Rect};
use ggez::input::mouse::MouseButton;

use ggez::input::keyboard::Key;

use ggez::{Context, GameResult, glam::Vec2};

use crate::game::map::position::RelativePosition;
use crate::menu::action::BtnAction;

use super::{button::Button, text::MenuText};

pub const COL_BG_MENU: Color = Color::new(0.118, 0.075, 0.086, 1.0);
pub const COL_BG_MENU_PAUSE: Color = Color::new(0.118, 0.075, 0.086, 0.95);
pub const COL_BG_MENU_GAME_OVER: Color = Color::new(0.484, 0.196, 0.212, 1.0);

pub const COL_TITEL_GREYISH: Color = Color::new(0.804, 0.804, 0.804, 1.0);
pub const COL_TITEL_REDISH: Color = Color::new(0.961, 0.275, 0.42, 1.0);

pub const COL_TEXT: Color = Color::new(0.89, 0.894, 0.859, 1.0);

pub const COL_BUTTON: Color = Color::new(0.434, 0.296, 0.375, 1.0);
pub const COL_BUTTON_HOVER: Color = Color::new(0.961, 0.275, 0.42, 1.0);
pub const COL_BUTTON_SHADOW: Color = Color::new(0.288, 0.153, 0.296, 1.0);

pub struct Menu {
    pub texts: Vec<MenuText>,
    pub buttons: Vec<Button>,

    key_bindings: Vec<(Key, BtnAction)>,

    bg_color: Color,
}

impl Menu {
    pub fn new() -> Self {
        Self {
            texts: Vec::new(),
            buttons: Vec::new(),
            key_bindings: Vec::new(),
            bg_color: Color::BLACK,
        }
    }

    pub fn iterate_buttons_to_key_bindings(&mut self) {
        let bindings: Vec<(Key, BtnAction)> = self
            .buttons
            .iter()
            .map(|btn| (btn.associated_key.clone(), btn.action.clone()))
            .collect();

        self.key_bindings.extend(bindings);
    }

    pub fn set_bg_color(&mut self, new_color: Color) {
        self.bg_color = new_color;
    }

    pub fn add_text(&mut self, text: MenuText) {
        self.texts.push(text);
    }

    pub fn add_button(&mut self, button: Button) {
        self.buttons.push(button);
    }

    // Handles all button interactions
    pub fn update(&mut self, ctx: &Context, mouse_was_down: &mut bool) -> Option<BtnAction> {
        let mouse_down = ctx.mouse.button_pressed(MouseButton::Left);

        // Detect only the initial click
        let just_pressed = mouse_down && !*mouse_was_down;

        *mouse_was_down = mouse_down;

        // Update hover states.
        for button in &mut self.buttons {
            button.update(ctx);
        }

        // Mouse Input: Check for button clicks
        if just_pressed {
            for button in &self.buttons {
                if let Some(action) = button.click() {
                    return Some(action);
                }
            }
        }

        // Keyboard input
        for (key, action) in &self.key_bindings {
            if ctx.keyboard.is_logical_key_just_pressed(key) {
                return Some(action.clone());
            }
        }

        None
    }

    // Renders all menu elements
    pub fn draw(&self, ctx: &mut Context, canvas: &mut Canvas) -> GameResult {
        let (window_width, window_height) = ctx.gfx.drawable_size();
        let screen_rect = Rect::new(0.0, 0.0, window_width, window_height);

        // Button background
        let background = Mesh::new_rectangle(ctx, DrawMode::fill(), screen_rect, self.bg_color)?;

        canvas.draw(&background, DrawParam::default());

        for text in &self.texts {
            text.draw(ctx, canvas)?;
        }

        for button in &self.buttons {
            button.draw(ctx, canvas)?;
        }

        Ok(())
    }
}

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
        RelativePosition::new(self.x + self.width / 2.0, self.y + self.height / 2.0)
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
            self.y() + dy,
        )
    }
}
