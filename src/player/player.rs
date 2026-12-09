
use ggez::{GameResult, Context, graphics::{self, Color, Mesh, Canvas, DrawMode, Rect}};

use crate::{input::input_manager::Action::{Crouch, Jump, Left, LookBack, Pause, Right, Shoot}, object::creature::Creature, player::player::State::OnGround};
use crate::input::input_manager::InputManager;

//how to connect with Key Bindings?
#[derive(PartialEq)]
pub enum State {
    OnGround,
    InAir,
}

pub struct Player {
    //TODO: implement creature
    //pub creature: Creature, // they basically use the same stuff soo?
    //should I use creature or rather not?
    pub state: State,
    pub x: f32,
    pub y: f32,

    pub width: f32,
    pub height: f32,

    pub vx: f32, //current horizontal velocity
    pub vy: f32, //current vertical velocity

    pub jump_force: f32,

    pub max_speed: f32,
    pub acceleration: f32, //how fast the player gets faster
    pub friction: f32, //how fast the player stops
    pub gravity: f32,

    pub facing_right: bool, //1 for right, -1 for left, f32 to avoid too many type conversions


    //coyote_timer: f32, //time that the player has after leaving the platform, before he falls down and is officially inAir
    //jump_buffer_timer: f32, //to store Jumps when in air so jumping feels more fluent and snappy
                        //the rest either requires further design or depends on other people's choices (keybinds etc.)
}

impl Player {

    pub fn new() -> Self{
        Self {
            //creature: Creature::new(),
            //maybe also put x and y and some other fields into creature?
            state: State::InAir,
            x: 0.0,
            y: 0.0,
            width: 20.0,
            height: 40.0,
            vx: 0.0,
            vy: 0.0,
            jump_force: 40.0,
            max_speed: 10.0,
            acceleration: 100.0,
            friction: 100.0,
            gravity: 3.0,
            facing_right: true,
        }
    }

    //1.0 for right and -1.0 for left
    fn run(&mut self, move_dir: f32) {
        //do I have to manage smth with delta time in the future?
        if move_dir == 0.0 {
            if self.vx > 0.0 {
                self.vx = (self.vx - self.friction).max(0.0);
            }
            else if self.vx < 0.0 {
                self.vx = (self.vx + self.friction).min(0.0);
            }
            //if horizontal velocity is already 0 do nothing
        } else {
            self.vx += move_dir * self.acceleration;
            //limits the speed in both directions
            self.vx = self.vx.clamp(-self.max_speed, self.max_speed);
        }
    }

    //no & before the f32, because f32 implements the copy trait
    pub fn update(&mut self, window_height: f32, input_manager: &InputManager) {
        /*
        self.handle_movement();
        self.handle_actions();

         */
        //rather check pause in main I guess
        //this many if statements feels like the code is overthinking its life
        let mut move_dir = 0.0;

        if input_manager.is_down(Right) {
            move_dir = 1.0;
        }
        if input_manager.is_down(Left) {
            move_dir = -1.0;
        }

        self.run(move_dir);

        if input_manager.is_just_pressed(Shoot) {
            //shoot note
        }
        if input_manager.is_down(LookBack) {
            self.facing_right = false;
            //euridyke gets dragged into the underworld?
        }
        else {
            self.facing_right = true;
        }

        //oh no spaghetti code, will untangle this next week
        if self.state == State::OnGround {
            
            
            if input_manager.is_just_pressed(Jump) {
                self.vy = -self.jump_force;
                self.state = State::InAir;
            }

            if input_manager.is_just_pressed(Crouch) {
                //TODO
            }
        }
        //for variable jump height, idk if you guys want this
        if input_manager.is_just_released(Jump) && self.vy > 0.0 {
            self.vy *= 0.5;
        }

        if self.state == State::InAir {
            let current_gravity: f32 = if self.vy < 0.0 {
                self.gravity * 1.5 //apparently its common that characters fall faster, than they rise, just like me
            } else {
                self.gravity
            };
            self.vy += current_gravity;
        }

        //after all the input handling and changing of velocities x and y can finally be updatet
        self.x += self.vx;
        self.y += self.vy;

        //just a quick check for ground collision
        let y_bound = window_height - self.height;
        if self.y >= y_bound {
            self.y = y_bound;
            self.vy = 0.0;
            self.state = State::OnGround;
        }
    }


    pub fn draw (&self, ctx: &mut Context, canvas: &mut Canvas) -> GameResult {
        //render sprites or smth like that
        //here the floating point position of player should be rounded
        

        //Rect is only a struct with 4 points, no color, no borders 
        let body_rect = Rect::new(self.x, self.y, self.width, self.height);
        //builds a drawable mesh (triangle and color) for the GPU
        //check this error handling in the future
        let body_mesh = Mesh::new_rectangle(ctx, DrawMode::fill(), body_rect, Color::BLUE)?;

        canvas.draw(&body_mesh, graphics::DrawParam::default());
        Ok(())
    }

}
