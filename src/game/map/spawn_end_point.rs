use crate::game::map::position::{Position, XGame};

#[allow(dead_code)]
/// defines where in the level the player spawns and which x-coordinate is the finish line
pub struct PositionSpawnEnd {
    spawn_point: Position,
    finish_line: XGame,
}
