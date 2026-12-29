/*

use crate::entity::movement::MovementProperties;
use crate::game::map::position::{XGame, YGame};
use crate::input::input_manager::HorizontalDirection; //change that later, thats not the place to be



impl PhysicalProperties {

     fn new(mass: f32, vx: XGame, vy: YGame, movement: MovementProperties, jump_force: YGame, max_speed: XGame, acceleration: XGame, turning_acceleration: XGame, friction: XGame) -> Self {
            Self {
                mass,
                vx,
                vy,
                movement,
                max_speed,
                acceleration,
                turning_acceleration,
                friction,
            }
        }

    pub fn create_physics_for(kind: CreatureType) -> Self {
        match kind {
            //rather load this out of a file?
            //instead of putting mass to 0.0 introduce a parameter is_affected_by_gravity?
            Orpheus => Self::new(3.0, 0.0, 0.0, JumpRun, 40.0, 10.0, 5.0, 2.0, 5.0),
            Eurydice => Self::get_physics_for(Orpheus),
            Snake => Self::new(1.0, 0.0, 0.0, StraightHorizontally, 0.0, 8.0, 4.0, 2.0, 4.0),
            Ghost => Self::new(0.0, 0.0, 0.0, FlyingWobbly { frequency: (150.0), amplitude: (25.0), base_y: (0.0), timer: (0.0) }, 0.0, 5.0, 1.0, 1.5, 1.0),
            Bat => Self::new(0.0, 0.0, 0.0, FlyingWobbly { frequency: (300.0), amplitude: (50.0), base_y: (0.0), timer: (0.0) }, 0.0, 12.0, 6.0, 2.0, 6.0),
            }
        }




}


//different movement properties (structs) depending on which movementType you have
//physics: Every object has a gravity_scalar and a velocity

*/
