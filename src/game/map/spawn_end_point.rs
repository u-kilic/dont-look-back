use crate::game::map::position::{Position, XGame};

#[allow(dead_code)]
/// defines where in the level the player spawns and which x-coordinate is the finish line
pub struct PositionSpawnEnd {
    pub spawn_point: Position,
    pub finish_line: XGame,
}

impl PositionSpawnEnd {
    pub fn reached_finish_line(&self, position_current: Position) -> bool {
        position_current.get_x() >= self.finish_line
    }
}
