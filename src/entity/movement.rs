use crate::{
    entity::creatures::creature::Creature,
    game::map::position::{XGame, YGame},
};
use std::f32::consts::PI;

//TODO: Frequency checken

#[derive(Clone, Copy)]
pub enum Direction {
    Right,
    Left,
}

impl Direction {
    pub fn as_scalar(self) -> f32 {
        match self {
            Self::Right => 1.0,
            Self::Left => -1.0,
        }
    }
}

pub enum MovementType {
    JumpRunner(JumpRunner),
    WobblyFlyer(WobblyFlyer),
    Straight,
}

pub struct JumpRunner {
    state: State,
    jump_force: YGame,
}

pub struct WobblyFlyer {
    //base_y: YGame,
    amplitude: YGame,
    frequency: f32, //f ist momentan Schwingungen pro Frame, weil kein delta time, in Zukunft lieber period T (Schwingungszeit) speichern
    timer: f32,
}

#[derive(PartialEq)]
enum State {
    OnGround,
    InAir,
}

impl JumpRunner {
    pub fn jump(&mut self, vy: &mut YGame) {
        if self.state == State::OnGround {
            *vy = -self.jump_force;
            self.state = State::InAir;
        }
    }

    pub fn land(&mut self) {
        //set vy to 0?
        self.state = State::OnGround;
    }
}

impl WobblyFlyer {
    pub fn float_up_and_down(&mut self, vy: &mut YGame) {
        //relies on frames
        //auf eine Schwingungsdauer beschränken
        self.timer = (self.timer + 1.0) % (1.0 / self.frequency);

        //y = a + sin(b * x + c) + d
        //b = 2 * PI / T (für horizontale Streckung/Stauchung)
        //T = 1 / f
        //b = 2 * PI * f
        //1. Ableitung = vy? => Gibt die Steigung an einer stelle an also wie schnell sich y verändert
        //y = base_y + self.amplitude * sine(2 * PI * f * self.timer); => ableiten nach timer, weil das ist das x sozusagen
        let b = self.frequency * 2.0 * PI;
        *vy = (b * self.amplitude) * (b * self.timer).cos();
    }
}

pub trait Mover {
    // creatures/player/projectiles that can move left or right
    fn move_dir(&mut self, direction: Direction);
}

pub trait Jumper {
    // creatures that don't have this are fliers, unaffected by gravity
    fn jump(&mut self); // just the initial launching self off the ground with accelaration
}

impl Jumper for Creature {
    //not every creature can jump, only orpheus and eurydice, how do I solve this properly?
    fn jump(&mut self) {
        if let MovementType::JumpRunner(_) = &self.mov.mov_type {
            jump_up(&mut self.mov);
        }
    }
}

impl Mover for Creature {
    fn move_dir(&mut self, direction: Direction) {
        match &self.mov.mov_type {
            MovementType::JumpRunner(_) | MovementType::Straight => {
                move_horizontally(&mut self.mov, direction)
            }
            MovementType::WobblyFlyer(_) => fly_wobbly(&mut self.mov, direction),
        }
    }
}

pub fn move_horizontally(mov: &mut MovementProperties, direction: Direction) {
    let dir = direction.as_scalar();
    let acceleration = dir * mov.acc * calculate_turning_boost(dir, mov);

    mov.vx += acceleration;
    mov.vx = mov.vx.clamp(-mov.max_speed, mov.max_speed);
}

fn calculate_turning_boost(dir: f32, mov: &MovementProperties) -> f32 {
    let is_turning = mov.vx != 0.0 && dir.signum() != mov.vx.signum();

    if is_turning {
        mov.turning_boost
    } else {
        1.0 //no turning boost
    }
}

fn jump_up(mov: &mut MovementProperties) {
    if let MovementType::JumpRunner(jump_runner) = &mut mov.mov_type {
        jump_runner.jump(&mut mov.vy);
    }
}

fn fly_wobbly(mov: &mut MovementProperties, direction: Direction) {
    if let MovementType::WobblyFlyer(wobbly_flyer) = &mut mov.mov_type {
        wobbly_flyer.float_up_and_down(&mut mov.vy);
    }
    move_horizontally(mov, direction);
}

pub struct MovementProperties {
    mov_type: MovementType,
    vx: XGame,
    vy: YGame,
    acc: XGame,
    turning_boost: XGame,
    max_speed: XGame,
    friction: XGame,
    gravity_scalar: YGame,
    //friction and gravity_scale and acc?
}

impl MovementProperties {
    fn apply_gravity(&mut self) {
        // now the default gravity input is 1.0 radther than a random number
        let applied_gravity = self.gravity_scalar; //* world_gravity;
        let current_gravity: f32 = if self.vy > 0.0 {
            applied_gravity * 1.5 //its common that characters fall faster, than they rise
        } else {
            applied_gravity
        };
        self.vy += current_gravity;
    }

    fn apply_friction(&mut self) {
        if self.vx > 0.0 {
            self.vx = (self.vx - self.friction).max(0.0);
        } else if self.vx < 0.0 {
            self.vx = (self.vx + self.friction).min(0.0);
        }
    }
}

//JumpRunner: orpheus and euridyce, maybe also other creatures (bat for now)
//WobbyFlier: Notes and Ghosts
//Runner: Shell, Snake, also stuff in the air that flies straight?

//everybody has a straight left to right function with acceleration, stopping functions over apply_friction in physics.rs

//WobbyFlier has extra float up and down function, and amplitude, frequency, timer
//JumpRunner has extra jump() function and jump_force and state
//Runner has no extra

//either: Every entity has different structs for their abilites,
//for Example Orpheus jump, run and shoot ability
//Ghost fly and attack ability
//Idea 1: Store abilities as structs, so that Every creature has a Vec of Abilities
//if you want to call a function you would have to acces orpheus.abilities[jump].jump()? that would be a no go
//Idea 2: orpheus implements traits like Mover, Jumper or Shooter so you can just call orpheus.jump
//maybe put that into a file creature_behavior? or just put it in creature or creature abilities?
//traits at one place? But attacking is only for enemies
//Shooting is for a lot of creatures
//Maybe do an creature_abilities?

/*
eurydice.move(LEFT|RIGHT)
eurydice.jump()

ghost.move(LEFT|RIGHT)

enemy.patrol()
enemy.attack()
gravity scalar

 */
