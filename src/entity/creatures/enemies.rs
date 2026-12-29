/*
use crate::entity::hitbox::Hitbox;



enum State {
    Patrol,
    Chase,
    Attack,
}

pub struct Enemy {
    creature: Creature, //hitbox, so position, width height, health and sprites
    state: State,
}

pub trait Attacking {

}

pub trait Patroling {

}

pub trait Chasing {
    
}



impl Enemy {
    pub fn new(kind: EnnemyType, creature: Creature, movement: MovementType, physics: PhysicalProperties) -> Self{
        Self {
            kind: kind,
            attr: creature,
            movement: movement,
            physics: physics,
        }
    }

    pub fn update(dt: f32) {
        match self.state {
            Patrol => patrol(),
            Chase => chase(),
            Attack => attack(),
        }
    }

    //get x min
    fn get_x (&self) -> XGame {
        self.attr.hitbox.x_min //or over getters and setters?
    }

    //get y max
    fn get_y(&self) -> YGame {
        self.attr.hitbox.y_max
    }

    fn set_x(&mut self, x: XGame) {
        self.attr.hitbox.x_min = x;
    }

    fn set_y(&mut self, y: YGame) {
        self.attr.hitbox.y_max = y;
    }

    fn patrol() {
        match self.movement {
            Running => self.patrol_flying(), //just straight from left to right,
            Flying => self.patrol_running(), //horizontal sine wave,
        }
        check_for_chase(player_position, trigger_distance);
    }

    fn patrol_flying(&mut self) {
        //a is the amplitude
        //b = 1 is the frequency, how fast the enemy goes up and down
        //x = delta_time
        self.set_y(a * sine(1 * (delta_time)) + spawn_y);
    }

    fn patrol_running(&mut self) {
        match self.horizontal_direction {
            Right => right(),
            Left => left(),
            Idle => stop_moving(),
        }
        update_positions;
        self.collect_and_resolve_collisions_and_turn_horizontal_direction();
        self.set_x()
    }


    fn check_for_chase(player_position: Position, trigger_distance: GameScalar) {
        //pythagoreon theorem (Satz des Pythagoras)
        //a^2 + b^2 = c^2
        // c (dist) = sqrt(dist_a^2 + dist_b^2)
        if c <= trigger_distance {
            self.state = Chase;
        }
    }

    fn move_towards(player_position: Position) {
        //check the x of the player
    }
}

*/
