// TODO überprüfen ob Datei nach dem Merge mit mod richtig eingebunden für cargo fmt

use serde::Deserialize;

use crate::game::map::tile_map::MapError;

// pub enum TileCategorie {
//     Tile, //first layer with all tiles 
//     TileDeco,
// }

#[allow(dead_code)] // for now, because it will be used in the future
#[derive(Deserialize)]
pub enum Tile {
    Breakable {
        tile_type: BreakableTile,
        state: BreakableState,
    },
    Unbreakable(UnbreakableTile),
    Air,
}

#[derive(Deserialize)]
pub enum UnbreakableTile {
    Ground,
    Stone,
    //Spikes, //maybe later in seperate categorie Hazard since it behaves different regarding Collision eg
    Bridge, //if you stand under the bridge and jump, you stand on it
}

#[allow(dead_code)] // for now, because it will be used in the future
#[derive(Deserialize)]
pub enum BreakableTile {
    SandStone,
    MysteryLoot(MysteryLootType),
}

#[derive(Deserialize)]
pub enum BreakableState {
    Intact,
    Destroyed,
}

#[derive(Deserialize)]

pub enum MysteryLootType {
    Coin,
    Life,
    Potion,
    Note,
}

#[derive(Deserialize)]

pub enum TileDeco {
    //in the background, character can pass all of them without collision or effect
    AirDeco,
    Ruins,
    StoneDeco,
    Plant,
}

impl TryFrom<u8> for Tile {
    type Error = MapError;
    /// Rust Doc
    /// 0=Air, Unbreakables 1-39, Breakables 40-79, MysteryLootTypes >= 80
    /// 0 = Air,
    /// 1 = Unbreakable Ground,
    /// 2 = Unbreakable Stone,
    /// 3 = Unbreakable Bridge,
    /// 40 = Breakable Sandstone,
    /// 80 = MysteryBox Coin,
    /// 81 = MysteryBox Life,
    /// 82 = MysteryBox Potion,
    /// 83 = MysteryBox Note
    fn try_from(id: u8) -> Result<Self, Self::Error> {
        match id {
            0 => Ok(Tile::Air),
            1 => Ok(Tile::Unbreakable(UnbreakableTile::Ground)),
            2 => Ok(Tile::Unbreakable(UnbreakableTile::Stone)),
            3 => Ok(Tile::Unbreakable(UnbreakableTile::Bridge)),
            40 => Ok(Tile::Breakable {
                tile_type: BreakableTile::SandStone,
                state: BreakableState::Intact,
            }),
            80 => Ok(Tile::Breakable {
                tile_type: BreakableTile::MysteryLoot(MysteryLootType::Coin),
                state: BreakableState::Intact,
            }),
            81 => Ok(Tile::Breakable {
                tile_type: BreakableTile::MysteryLoot(MysteryLootType::Life),
                state: BreakableState::Intact,
            }),
            82 => Ok(Tile::Breakable {
                tile_type: BreakableTile::MysteryLoot(MysteryLootType::Potion),
                state: BreakableState::Intact,
            }),
            83 => Ok(Tile::Breakable {
                //add different potion types later on
                tile_type: BreakableTile::MysteryLoot(MysteryLootType::Note),
                state: BreakableState::Intact,
            }),
            _ => Err(MapError::InvalidTileId(id)),
        }
    }
}

impl TryFrom<u8> for TileDeco {
    type Error = MapError;
    /// Rust Doc
    /// 0=Air, Else >= 1
    /// 0 = Air,
    /// 1 = Ruins,
    /// 2 = Stone,
    /// 3 = Plant
    fn try_from(id: u8) -> Result<Self, Self::Error> {
        match id {
            0 => Ok(TileDeco::AirDeco),
            1 => Ok(TileDeco::Ruins),
            2 => Ok(TileDeco::StoneDeco),
            3 => Ok(TileDeco::Plant),
            _ => Err(MapError::InvalidTileId(id)),
        }
    }
}