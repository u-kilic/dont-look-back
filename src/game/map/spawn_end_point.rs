use crate::game::map::position::{Position, XGame};

#[allow(dead_code)]
/// defines where in the level the player spawns and which x-coordinate is the finish line
pub struct PositionSpawnEnd {
    pub spawn_point: Position,
    pub finish_line: XGame, // a vertical line instead of Position, so you can cross the finish line with a jump for example
}

impl PositionSpawnEnd {
    #[allow(dead_code)]
    pub fn reached_finish_line(&self, position_current: Position) -> bool {
        position_current.x() >= self.finish_line
    }
}
