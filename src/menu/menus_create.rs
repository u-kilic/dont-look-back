use ggez::Context;
use ggez::input::keyboard::Key;
use ggez::winit::keyboard::NamedKey;

use crate::game::map::position::RelativePosition;
use crate::menu::action::BtnAction;
use crate::menu::menu_elements::{
    COL_BG_MENU, COL_BG_MENU_GAME_OVER, COL_BG_MENU_PAUSE, COL_TITEL_GREYISH, COL_TITEL_REDISH,
    RelativeRect,
};
use crate::menu::menu_handler::MenuManager;
use crate::menu::text::{SIZE_SUB_SUB_TITLE, SIZE_SUB_TITLE, SIZE_TEXT, SIZE_TITLE};

use super::{button::Button, text::MenuText};

pub fn create_menus(ctx: &Context) -> MenuManager {
    let mut menus = MenuManager::new();

    menus.pause_menu.set_bg_color(COL_BG_MENU_PAUSE);
    menus.main_menu.set_bg_color(COL_BG_MENU);
    menus.won_menu.set_bg_color(COL_BG_MENU);
    menus.game_over_menu.set_bg_color(COL_BG_MENU_GAME_OVER);

    // MAIN MENU

    menus.main_menu.add_text(MenuText::new_col_scale(
        "A TRust Game",
        RelativePosition::new(0.5, 0.2),
        COL_TITEL_REDISH,
        SIZE_SUB_SUB_TITLE,
    ));

    // menus.main_menu.add_text(MenuText::new_col_scale(
    //     "________________",
    //     RelativeRect::center(0.5, 0.16, 0.7, 0.2).translate(ctx, -0.005, 0.005),
    //     COL_TITEL_GREYISH,
    //     SIZE_TITLE,
    // ));

    // menus.main_menu.add_text(MenuText::new_col_scale(
    //     "________________",
    //     RelativeRect::center(0.5, 0.16, 0.7, 0.2),
    //     COL_TITEL_REDISH,
    //     SIZE_TITLE,
    // ));

    menus.main_menu.add_text(MenuText::new_col_scale(
        "Don't look back!",
        RelativePosition::new(0.5, 0.3).translate(ctx, -0.005, 0.005),
        COL_TITEL_GREYISH,
        SIZE_TITLE,
    ));

    menus.main_menu.add_text(MenuText::new_col_scale(
        "Don't look back!",
        RelativePosition::new(0.5, 0.3),
        COL_TITEL_REDISH,
        SIZE_TITLE,
    ));

    // menus.main_menu.add_text(MenuText::new_col_scale(
    //     "________________",
    //     RelativePosition::new(0.5, 0.33).translate(ctx, -0.005, 0.005),
    //     COL_TITEL_GREYISH,
    //     SIZE_TITLE,
    // ));

    // menus.main_menu.add_text(MenuText::new_col_scale(
    //     "________________",
    //     RelativePosition::new(0.5, 0.33),
    //     COL_TITEL_REDISH,
    //     SIZE_TITLE,
    // ));

    menus.main_menu.add_text(MenuText::new(
        "Welcome to your journey through the underworld...",
        RelativePosition::new(0.5, 0.39),
    ));

    menus.main_menu.add_button(Button::new(
        "[1] Show the way",
        RelativeRect::center(0.5, 0.525, 0.3, 0.1),
        BtnAction::StartGame,
        Key::Character("1".into()),
    ));

    menus.main_menu.add_button(Button::new(
        "[2] Close/open heart to music",
        RelativeRect::center(0.5, 0.665, 0.3, 0.1),
        BtnAction::MuteUnmuteAudio,
        Key::Character("2".into()),
    ));

    menus.main_menu.add_button(Button::new(
        "[ESC] Leave Euridice",
        RelativeRect::center(0.5, 0.81, 0.3, 0.1),
        BtnAction::QuitGame,
        Key::Named(NamedKey::Escape),
    ));

    // PAUSE MENU

    menus.pause_menu.add_text(MenuText::new_col_scale(
        "PAUSED",
        RelativePosition::new(0.5, 0.2),
        COL_TITEL_GREYISH,
        SIZE_TITLE,
    ));

    menus.pause_menu.add_text(MenuText::new_col_scale(
        "Fancy a break by the river Lethe?",
        RelativePosition::new(0.5, 0.3),
        COL_TITEL_REDISH,
        SIZE_SUB_SUB_TITLE,
    ));

    menus.pause_menu.add_button(Button::new(
        "[1] Continue journey",
        RelativeRect::center(0.5, 0.5, 0.3, 0.1),
        BtnAction::ResumeGame,
        Key::Character("1".into()),
    ));

    menus.pause_menu.add_button(Button::new(
        "[2] Close/open heart to music",
        RelativeRect::center(0.5, 0.65, 0.3, 0.1),
        BtnAction::MuteUnmuteAudio,
        Key::Character("2".into()),
    ));

    menus.pause_menu.add_button(Button::new(
        "[ESC] Main Menu",
        RelativeRect::center(0.5, 0.8, 0.3, 0.1),
        BtnAction::BackToMainMenu,
        Key::Named(NamedKey::Escape),
    ));

    // WON MENU

    menus.won_menu.add_text(MenuText::new_col_scale(
        "GODLY CHALLENGE COMPLETED!",
        RelativePosition::new(0.5, 0.35),
        COL_TITEL_GREYISH,
        SIZE_SUB_TITLE,
    ));

    menus.won_menu.add_text(MenuText::new_col_scale(
        "Congratulations, heroes!",
        RelativePosition::new(0.5, 0.45),
        COL_TITEL_REDISH,
        SIZE_SUB_SUB_TITLE,
    ));

    menus.won_menu.add_button(Button::new(
        "[1] Next Challenge",
        RelativeRect::center(0.5, 0.62, 0.3, 0.1),
        BtnAction::NextLevel,
        Key::Character("1".into()),
    ));

    menus.won_menu.add_button(Button::new(
        "[ESC] Main Menu",
        RelativeRect::center(0.5, 0.75, 0.3, 0.1),
        BtnAction::BackToMainMenu,
        Key::Named(NamedKey::Escape),
    ));

    // GAME OVER MENU

    menus.game_over_menu.add_text(MenuText::new_col_scale(
        "GAME OVER!",
        RelativePosition::new(0.5, 0.2),
        COL_TITEL_GREYISH,
        SIZE_TITLE,
    ));

    menus.game_over_menu.add_text(MenuText::new_col_scale(
        "For this is the path to paradise and likewise the road to ruin.",
        RelativePosition::new(0.5, 0.28),
        COL_TITEL_GREYISH,
        SIZE_TEXT,
    ));

    menus.game_over_menu.add_button(Button::new(
        "[1] Retry",
        RelativeRect::center(0.5, 0.45, 0.3, 0.1),
        BtnAction::RestartLevel,
        Key::Character("1".into()),
    ));

    menus.game_over_menu.add_button(Button::new(
        "[ESC] Main Menu",
        RelativeRect::center(0.5, 0.58, 0.3, 0.1),
        BtnAction::BackToMainMenu,
        Key::Named(NamedKey::Escape),
    ));

    menus.game_over_menu.add_text(MenuText::new_col_scale(
        "Maybe next time, little songbird!",
        RelativePosition::new(0.5, 0.8),
        COL_TITEL_REDISH,
        SIZE_SUB_SUB_TITLE,
    ));

    menus.main_menu.iterate_buttons_to_key_bindings();
    menus.pause_menu.iterate_buttons_to_key_bindings();
    menus.won_menu.iterate_buttons_to_key_bindings();
    menus.game_over_menu.iterate_buttons_to_key_bindings();

    menus
}
