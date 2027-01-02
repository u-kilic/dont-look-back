use crate::{
    Game, entity::{
        creature::Creature, hitbox::Hitbox, item::ItemDrop, player::Player, projectile::Projectile,
    }, game::{
        gamestate::GameState, map::{position::Position, spawn_end_point::PositionSpawnEnd, tile::Tile, tile_map::{TileMap, derive_collidable_tiles}},
    }, helpers::collision::check_win,
};
use ggez::{Context, GameResult, graphics::Canvas};

pub const DEFAULT_GRAVITY: f32 = 1.0;

#[allow(dead_code)]
#[derive()]
pub struct Level {
    pub player: Player,
    pub tile_map: TileMap,
    //pub pixel_map: PixelMap,
    pub creatures: Vec<Creature>,
    pub enemy_projectiles: Vec<Projectile>,
    pub player_projectiles: Vec<Projectile>,
    pub items: Vec<ItemDrop>,
    pub collidable_tiles: Vec<(Position, Tile)>,
    pub gravity: f32, // a multiplier on normal gravity, default 1
    //pub background: Image,
    pub spawn_end_point: PositionSpawnEnd,
    pub winbox: Hitbox,
}

#[allow(dead_code)]
impl Level {
    pub fn new(
        tile_map: TileMap,
        creatures: Vec<Creature>,
        gravity: f32,
        //background: Image,
        spawn_end_point: PositionSpawnEnd,
        winbox: Hitbox,
    ) -> Self {
        let collidable_tiles: Vec<(Position, Tile)> = derive_collidable_tiles(&tile_map);
        Level {
            player: Player::spawn_new(spawn_end_point.spawn_point, gravity),
            enemy_projectiles: Vec::new(),
            player_projectiles: Vec::new(),
            items: Vec::new(),
            tile_map,
            creatures,
            gravity,
            //background,
            spawn_end_point,
            winbox,
            collidable_tiles,
        }
    }
}

impl Game {
    #[allow(unused_variables)]
    /// Updates the current level and handles user interactions
    pub fn update_current_level(&mut self, ctx: &mut Context) -> GameResult {
        let (window_width, window_height) = ctx.gfx.drawable_size();

        self.current_level
            .player
            .update(window_height, window_width, &self.input_manager);

        //has to stand at the end of update
        self.input_manager.end_update();

        if check_win(&self.current_level) {
            self.gamestate = GameState::WonLevel;
        }
        Ok(())
    }

    #[allow(unused_variables)]
    /// Renders the current levelS
    pub fn draw_current_level(&mut self, ctx: &mut Context, canvas: &mut Canvas) -> GameResult {
        // tiles first (bottom layer), then the player on top
        self.render.draw(canvas, &self.current_level.tile_map);
        let _ = self.current_level.player.draw(ctx, canvas);
        Ok(())
    }
}
