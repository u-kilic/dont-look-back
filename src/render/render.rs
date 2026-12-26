use crate::game::map::position::{Position, XGame, YGame};
use crate::game::map::tile::*;
use crate::game::map::tile_map::TileMap;
use ggez::graphics::{Canvas, Color, DrawMode, DrawParam, Mesh, Rect};
use ggez::{Context, GameError};

pub const TILE_SIZE: f32 = 50.0;

//const Background: Color = Color::new(0.0, 0.0, 1.0, 0.5); // background color for the canvas

//pub struct Player {
//     pub coordinates: [f32; 2],
//}

// player struct for testing purposes, will be removed later

#[derive(Clone, Copy)]
#[allow(dead_code)] // for now, until the level has a tile map
enum TileSprite {
    Ground,
    Stone,
    Bridge,
    SandStone,
    MysteryBox,
}

#[allow(dead_code)] // for now, until the level has a tile map
pub struct Render {
    tile_mesh: Mesh, //MESH FOR NOW, will be replaced with textures later possibly
}

#[allow(dead_code)] // for now, until the level has a tile map
impl Render {
    pub fn new(ctx: &Context) -> Result<Self, GameError> {
        let tile_mesh = Mesh::new_rectangle(
            //Mesh for now
            ctx,
            DrawMode::fill(),
            Rect::new(0.0, 0.0, TILE_SIZE, TILE_SIZE),
            Color::WHITE,
        )?;

        Ok(Render { tile_mesh })
    }

    pub fn draw(&self, canvas: &mut Canvas, map: &TileMap) {
        self.draw_tiles(canvas, map);
    }

    fn draw_tiles(&self, canvas: &mut Canvas, map: &TileMap) {
        let width = map.width as usize;
        for (i, tile) in map.tiles.iter().enumerate() {
            let x = i % width;
            let y = i / width;

            if let Some(sprite) = Self::sprite_of(tile) {
                let pos = Position::new(x as XGame * TILE_SIZE, y as YGame * TILE_SIZE);
                self.draw_sprite(canvas, sprite, pos);
            }
        }
    }

    fn sprite_of(tile: &Tile) -> Option<TileSprite> {
        match tile {
            Tile::Air => None,
            Tile::Unbreakable(kind) => Some(match kind {
                UnbreakableTile::Ground => TileSprite::Ground,
                UnbreakableTile::Stone => TileSprite::Stone,
                UnbreakableTile::Bridge => TileSprite::Bridge,
            }),
            Tile::Breakable { tile_type, state } => match state {
                BreakableState::Destroyed => None,
                BreakableState::Intact => Some(match tile_type {
                    BreakableTile::SandStone => TileSprite::SandStone,
                    BreakableTile::MysteryLoot(_) => TileSprite::MysteryBox,
                }),
            },
        }
    }

    fn draw_sprite(&self, canvas: &mut Canvas, sprite: TileSprite, pos: Position) {
        let color = match sprite {
            TileSprite::Ground => Color::new(0.4, 0.25, 0.1, 1.0),
            TileSprite::Stone => Color::new(0.5, 0.5, 0.5, 1.0),
            TileSprite::Bridge => Color::new(0.6, 0.4, 0.2, 1.0),
            TileSprite::SandStone => Color::new(0.9, 0.8, 0.5, 1.0),
            TileSprite::MysteryBox => Color::new(1.0, 0.8, 0.0, 1.0),
        };
        canvas.draw(
            &self.tile_mesh,
            DrawParam::default().dest([pos.x(), pos.y()]).color(color),
        );
    }
}
