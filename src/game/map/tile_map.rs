use crate::game::map::tile::BreakableState::{Destroyed, Intact};
use crate::game::map::tile::BreakableTile::{MysteryLoot, SandStone};
use crate::game::map::tile::MysteryLootType::{Coin, Life, Note, Potion};
use crate::game::map::tile::Tile::{self, Breakable, Empty, Unbreakable};
use crate::game::map::tile::TileDeco::{self, EmptyDeco, Plant, Ruins, StoneDeco};
use crate::game::map::tile::UnbreakableTile::{Bridge, Ground, Stone};

const TILE_SIZE: u32 = 16;
//13 x 20 tiles could be a good window

pub struct TileMap {
    width: u32,  //minimum of screen width/tile_size
    height: u32, //always the same
    //background: BackgroundEnum
    tiles: Box<[Tile]>,
    tiles_deco: Box<[Tile]>,
}

pub struct TileMapID {
    width: u32,  //minimum of screen width/tile_size
    height: u32, //always the same
    tiles: Box<[u8]>,
    tiles_deco: Box<[u8]>,
}

pub fn id_to_tile(tile_id: u8) -> Tile {
    match tile_id {
        // 0=Empty, Unbreakables 1-39, Breakables 40-79, MysteryLootTypes >= 80
        0 => Empty,
        1 => Unbreakable(Ground),
        2 => Unbreakable(Stone),
        3 => Unbreakable(Bridge),
        40 => Breakable {
            tile_type: SandStone,
            state: Intact,
        },
        80 => Breakable {
            tile_type: MysteryLoot(Coin),
            state: Intact,
        },
        81 => Breakable {
            tile_type: MysteryLoot(Life),
            state: Intact,
        },
        82 => Breakable {
            tile_type: MysteryLoot(Note),
            state: Intact,
        },
        83 => Breakable {
            //add different potion types later on
            tile_type: MysteryLoot(Potion),
            state: Intact,
        },
        _ => panic!("unknown tile while reading the map"),
    }
}

pub fn deco_id_to_tile(deco_tile_id: u8) -> TileDeco {
    match deco_tile_id {
        0 => EmptyDeco,
        1 => Ruins,
        2 => StoneDeco,
        3 => Plant,
        _ => panic!("unknown deco tile while reading the deco map"),
    }
}

//pub fn TileMapIDtoTileMap (tile_map_id: TileMapID) -> TileMap {} // todo

//pub fn PrintTileMap (tile_map_id: TileMapID) -> IO() {} // todo
