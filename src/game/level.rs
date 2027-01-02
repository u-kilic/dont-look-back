use ggez::{
    Context, GameResult,
    graphics::Canvas,
    winit::keyboard::{Key, NamedKey},
};
use serde::Deserialize;

use crate::{
    Game,
    entity::creature::Creature,
    game::map::{spawn_end_point::PositionSpawnEnd, tile_map::TileMap},
    menu::action::BtnAction,
};

#[allow(dead_code)]
pub const DEFAULT_GRAVITY: f32 = 1.0;

#[derive(Deserialize)]
#[allow(dead_code)]
pub struct Level {
    pub tile_map: TileMap,
    //pub pixel_map: PixelMap,
    pub creatures: Vec<Creature>,
    pub gravity: f32, // a multiplier on normal gravity, default 1
    //pub background: Image,
    pub spawn_end_point: PositionSpawnEnd,
}

#[allow(dead_code)]
impl Level {
    pub fn new(
        tile_map: TileMap,
        //pixel_map: PixelMap,
        creatures: Vec<Creature>,
        gravity: f32,
        //background: Image,
        spawn_end_point: PositionSpawnEnd,
    ) -> Self {
        Level {
            tile_map,
            //pixel_map, // this will change later to an auto-generate
            creatures,
            gravity,
            //background,
            spawn_end_point,
        }
    }
}

impl Game {
    /// Updates the current level and handles user interactions
    pub fn update_current_level(&mut self, ctx: &mut Context) -> GameResult<Option<BtnAction>> {
        let (window_width, window_height) = ctx.gfx.drawable_size();

        self.player
            .update(window_height, window_width, &self.input_manager);

        // Keyboard input
        if ctx
            .keyboard
            .is_logical_key_just_pressed(&Key::Named(NamedKey::Escape))
        {
            self.input_manager.end_update();
            return Ok(Some(BtnAction::PauseGame));
        }

        if self
            .current_level
            .spawn_end_point
            .reached_finish_line(self.player.position())
        {
            self.input_manager.end_update();
            return Ok(Some(BtnAction::FinishLevel));
        }

        //has to stand at the end of update
        self.input_manager.end_update();

        Ok(None)
    }

    /// Renders the current levelS
    pub fn draw_current_level(&mut self, ctx: &mut Context, canvas: &mut Canvas) -> GameResult {
        // tiles first (bottom layer), then the player on top
        self.render.draw(canvas, &self.current_level.tile_map);
        let _ = self.player.draw(ctx, canvas);
        Ok(())
    }
}

pub fn read_file_to_level(tile_map_filename: &str) -> Result<Level, LevelFileError> {
    // read file
    let content = std::fs::read_to_string(tile_map_filename)?;

    // parse
    let level: Level = serde_json::from_str(&content)?;
    //let tile_map = level.tile_map;

    if level.tile_map.width == 0 || level.tile_map.height == 0 {
        return Err(LevelFileError::InvalidTileMapDimensions);
    }
    let expected_count = (level.tile_map.width as usize) * (level.tile_map.height as usize);
    if level.tile_map.tiles.len() != expected_count {
        return Err(LevelFileError::InvalidTileCount);
    }
    if level.tile_map.tiles_deco.len() != expected_count {
        return Err(LevelFileError::InvalidTileDecoCount);
    }

    Ok(level)
}

#[derive(Debug, thiserror::Error)]
pub enum LevelFileError {
    #[error("File error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON parsing error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Invalid tilemap dimensions")]
    InvalidTileMapDimensions,

    #[error("Invalid normal-tile count")]
    InvalidTileCount,

    #[error("Invalid deco-tile count")]
    InvalidTileDecoCount,

    #[error("Invalid tile ID: {0}")]
    InvalidTileId(u8),
}
