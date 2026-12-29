use ggez::{Context, GameResult, graphics::Canvas};

use crate::menu::{action::BtnAction, menu_definition::Menu};

pub struct MenuManager {
    pub main_menu: Menu,
    pub pause_menu: Menu,
    pub won_menu: Menu,
    pub game_over_menu: Menu,
}

impl MenuManager {
    pub fn new() -> Self {
        Self {
            main_menu: Menu::new(),
            pause_menu: Menu::new(),
            won_menu: Menu::new(),
            game_over_menu: Menu::new(),
        }
    }

    pub fn update_main_menu(&mut self, ctx: &Context) -> Option<BtnAction> {
        self.main_menu.update(ctx)
    }

    pub fn update_pause_menu(&mut self, ctx: &Context) -> Option<BtnAction> {
        self.pause_menu.update(ctx)
    }

    pub fn update_won_menu(&mut self, ctx: &Context) -> Option<BtnAction> {
        self.won_menu.update(ctx)
    }

    pub fn update_game_over_menu(&mut self, ctx: &Context) -> Option<BtnAction> {
        self.game_over_menu.update(ctx)
    }

    pub fn draw_main_menu(&self, ctx: &mut Context, canvas: &mut Canvas) -> GameResult {
        self.main_menu.draw(ctx, canvas)
    }

    pub fn draw_pause_menu(&self, ctx: &mut Context, canvas: &mut Canvas) -> GameResult {
        self.pause_menu.draw(ctx, canvas)
    }

    pub fn draw_won_menu(&self, ctx: &mut Context, canvas: &mut Canvas) -> GameResult {
        self.won_menu.draw(ctx, canvas)
    }

    pub fn draw_game_over_menu(&self, ctx: &mut Context, canvas: &mut Canvas) -> GameResult {
        self.game_over_menu.draw(ctx, canvas)
    }
}
