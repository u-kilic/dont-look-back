mod menu;
mod sprites;
mod object;
mod player;
mod input;
mod render;
mod game;




use ggez::*;
use ggez::conf::{WindowMode, WindowSetup};
use ggez::{
    event::{self, EventHandler},
    graphics::{self, Canvas, Color},
    input::keyboard::KeyInput,
    winit::keyboard::PhysicalKey,
};

use ggez::{Context, ContextBuilder, GameResult};

use crate::object::creature::*;
use crate::input::input_manager::Action::*;
use crate::input::input_manager::*;
use render::render::{Render, Player};
use crate::game::map::tile_map::TileMap;
use crate::game::map::tile::*;

fn main() -> GameResult {
    let cb = ContextBuilder::new("dont_look_back", "Team 14")
        .window_setup(WindowSetup::default().title("dontlookback").vsync(true))
        .window_mode(WindowMode::default().dimensions(1600.0, 900.0));
       
    let (ctx, event_loop) = cb.build()?;
    let state = Game::new(&ctx)?;
    event::run(ctx, event_loop, state)
}

type XGame = u64; // to be used with game pixels
type YGame = u64;

type XTile = u64; // to be used with tiles 
type YTile = u64;

struct Camera {
    // will camera be only sidescrolling? can it move up/down?
    // it should probably be based on GamePixels in terms of x/y

    x_offset:XGame

}



struct Game {
    input_manager: InputManager,
    render: Render,
    player: Player,    //player for merging with render.rs might be CHANGED
    tile_map: TileMap,
   
    //pub player:Player,
    //pub tile_map:TileMap,
    //pub pixel_map:PixelMap,
    //pub world:World, //specific gravity, background
    //pub creatures:Vec<Creature>
}

impl Game {
    pub fn new(ctx: &Context) -> GameResult<Self> {
       
        let tile_map = TileMap {                    //Test map 
            width: 4,
            height: 2,
            tiles: vec![
                Tile::Air,
                Tile::Air,
                Tile::Unbreakable(UnbreakableTile::Bridge),
                Tile::Air,
                Tile::Unbreakable(UnbreakableTile::Ground),
                Tile::Unbreakable(UnbreakableTile::Stone),
                Tile::Unbreakable(UnbreakableTile::Ground),
                Tile::Unbreakable(UnbreakableTile::Ground),
            ],
            tiles_deco: vec![],
        };

        Ok(Game {
            input_manager: InputManager::new(ctx),
            render: Render::new(ctx)?,
            player: Player {
                coordinates: [400.0, 300.0],
            },
            tile_map,
        })
    }
}

impl ggez::event::EventHandler for Game {

    fn key_down_event(&mut self, _ctx: &mut Context, input: KeyInput, repeated: bool) -> Result<(), ggez::GameError> {

        if !repeated && let PhysicalKey::Code(key) = input.event.physical_key {
                self.input_manager.handle_key_down(key);
        }

        Ok(())
    }

    fn key_up_event(&mut self, _ctx: &mut Context, input: KeyInput) -> Result<(), ggez::GameError> {

        if let PhysicalKey::Code(key) = input.event.physical_key {
                self.input_manager.handle_key_up(key);
        }

        Ok(())
    }

    fn focus_event(&mut self, _ctx: &mut Context, gained: bool) -> Result<(), ggez::GameError> {
        //!gained means the player has clicked outside the window
        //maybe has to be removed to test
        if !gained {
            self.input_manager.clear();
        }
        Ok(())
    }

    fn update(&mut self, _ctx: &mut Context) -> Result<(), GameError> {

        
        //examples:
        if self.input_manager.is_just_pressed(Jump) {
            println!("JUMP");
        }
        if self.input_manager.is_down(Left) {
            println!("LEFT")
        }


        //render test 
         //self.player.coordinates[0]+=5.0 ;
        

        //has to stand at the end of update
        self.input_manager.end_update();
        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> GameResult {
        
        let mut canvas = Canvas::from_frame(ctx, Color::new(0.0, 0.0, 0.0, 1.0)); //black background for the canvas
        self.render.draw(ctx, &mut canvas, &self.player, &self.tile_map)?;
        canvas.finish(ctx)
    }
}

struct Image {} //some image type
struct ImageSize {}

