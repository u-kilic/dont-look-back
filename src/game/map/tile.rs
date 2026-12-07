// TODO überprüfen ob Datei nach dem Merge mit mod richtig eingebunden für cargo fmt

# [allow(dead_code)]
pub enum Tile {
    Breakable {
        tile_type: BreakableTile,
        state: BreakableState,
    },
    Unbreakable(UnbreakableTile),
    Empty,
}

# [allow(dead_code)]
pub enum UnbreakableTile {
    Ground,
    Stone,
    //Spikes, //maybe later in seperate categorie Hazard since it behaves different regarding Collision eg
    Bridge, //if you stand under the bridge and jump, you stand on it
}

# [allow(dead_code)]
pub enum BreakableTile {
    Normal,
    MysteryLoot(MysteryLoot),
}

# [allow(dead_code)]
pub enum BreakableState {
    Intact,
    Destroyed,
}

# [allow(dead_code)]
pub enum MysteryLoot {
    Coin,
    Life,
    Potion,
    Note,
}

# [allow(dead_code)]
pub enum TileDeco {
    //in the background, character can pass all of them without collision or effect
    Ruins,
    Stone,
    Plant,
}
