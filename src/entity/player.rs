use crate::{
    entity::{
        hitbox::Side,
        hitbox::{Collidable, CollisionType, Hitbox},
    },
    //sprites::sprite_manager::SpriteManager,
};

use ggez::{
    Context, GameResult,
    graphics::{self, Canvas, Color, DrawMode, Mesh, Rect},
};

use crate::input::input_manager::InputManager;
use crate::{
    XGame,
    YGame,
    input::input_manager::{
        Action::{Crouch, Jump, LookBack, Shoot},
        HorizontalDirection,
    },
};

#[derive(PartialEq)]
pub enum State {
    OnGround,
    InAir,
}

//in the future: subdivide into body, physics, state
#[allow(dead_code)]
pub struct Player {
    //TODO: implement creature
    //pub sprites: SpriteManager,
    pub hitbox: Hitbox,
    pub health: u8,

    state: State,
    x: XGame,
    y: YGame,

    width: XGame,
    height: YGame,

    vx: XGame, //current horizontal velocity
    vy: YGame, //current vertical velocity

    jump_force: YGame,
    max_speed: XGame,
    acceleration: XGame, //how fast the player gets faster
    turning_acceleration: XGame,
    friction: XGame, //how fast the player stops
    gravity: YGame,

    facing_right: bool, //1 for right, -1 for left, f32 to avoid too many type conversions

                        //coyote_timer
                        //jump_buffer_timer
}

#[allow(dead_code)]
impl Player {
    pub fn new() -> Self {
        Self {
            //sprites: SpriteManager::new(),
            hitbox: Hitbox::new(0.0, 0.0, 0.0, 0.0),
            health: 3,
            state: State::InAir,
            x: 0.0,
            y: 0.0,
            width: 20.0,
            height: 40.0,
            vx: 0.0,
            vy: 0.0,
            jump_force: 40.0,
            max_speed: 10.0,
            acceleration: 5.0, //what happens if I make a turn switch?
            turning_acceleration: 2.0,
            friction: 5.0, //acc and friction should be 25 to 50 percent of max speed
            gravity: 3.0,
            facing_right: true,
        }
    }

    pub fn update(&mut self, window_height: f32, window_width: f32, im: &InputManager) {
        //check pause in main
        //last_horizontal_input returns Left, Right or None
        self.handle_horizontal_movement(im.last_horizontal_input());

        self.handle_jumps(im);

        self.handle_actions(im);

        self.apply_gravity();

        self.update_positions();

        self.resolve_ground_collision(window_height);

        self.resolve_wall_collision(0.0, window_width - self.width);
    }

    pub fn draw(&self, ctx: &mut Context, canvas: &mut Canvas) -> GameResult {
        let body_rect = Rect::new(self.x, self.y, self.width, self.height);
        let body_mesh = Mesh::new_rectangle(ctx, DrawMode::fill(), body_rect, Color::BLUE)?;

        canvas.draw(&body_mesh, graphics::DrawParam::default());
        Ok(())
    }

    fn handle_horizontal_movement(&mut self, direction: HorizontalDirection) {
        match direction {
            HorizontalDirection::Right => self.run_horizontally(1.0),
            HorizontalDirection::Left => self.run_horizontally(-1.0),
            HorizontalDirection::None => self.stop_moving(),
        }
    }

    fn run_horizontally(&mut self, direction: f32) {
        let turning_boost = if self.vx != 0.0 && direction.signum() != self.vx.signum() {
            self.turning_acceleration
        } else {
            1.0 //no turning boost
        };

        self.vx += direction * self.acceleration * turning_boost;
        self.vx = self.vx.clamp(-self.max_speed, self.max_speed);
    }

    fn stop_moving(&mut self) {
        if self.vx > 0.0 {
            self.vx = (self.vx - self.friction).max(0.0);
        } else if self.vx < 0.0 {
            self.vx = (self.vx + self.friction).min(0.0);
        }
    }

    fn apply_gravity(&mut self) {
        let current_gravity: f32 = if self.vy > 0.0 {
            self.gravity * 1.5 //its common that characters fall faster, than they rise
        } else {
            self.gravity
        };
        self.vy += current_gravity;
    }

    fn jump(&mut self) {
        if self.state == State::OnGround {
            self.vy = -self.jump_force;
            self.state = State::InAir;
        }
    }

    fn update_positions(&mut self) {
        self.x += self.vx;
        self.y += self.vy;
    }

    fn handle_jumps(&mut self, im: &InputManager) {
        if im.is_just_pressed(Jump) {
            self.jump();
        }
        if im.is_just_released(Jump) && self.vy < 0.0 {
            //reduce jump height
            self.vy *= 0.5;
        }
    }

    fn handle_actions(&mut self, im: &InputManager) {
        if im.is_just_pressed(Crouch) {
            todo!()
        }
        if im.is_just_pressed(Shoot) {
            todo!()
        }
        if im.is_just_pressed(LookBack) {
            self.look_back();
        }
    }

    fn look_back(&mut self) {
        self.facing_right = false;
    }

    fn resolve_ground_collision(&mut self, window_height: f32) {
        let y_bound = window_height - self.height;
        if self.y >= y_bound && self.vy > 0.0 {
            self.y = y_bound;
            self.vy = 0.0;
            self.state = State::OnGround;
        }
    }
 
    fn resolve_wall_collision(&mut self, left_border: f32, right_border: f32) {
        if self.x < left_border || self.x > right_border {
            self.x = self.x.clamp(left_border, right_border);
            self.vx = 0.0;
        }
    }
}


impl Collidable for Player {
    fn get_hitbox(&self) -> &Hitbox {
        &self.hitbox
    }

    fn get_hitbox_mut(&mut self) -> &mut Hitbox {
        &mut self.hitbox
    }

    fn collision_type(&self) -> CollisionType {
        CollisionType::PlayerC
    }

    fn on_collision(&mut self, collider: CollisionType, direction: Side) {
        match collider {
            CollisionType::TileC => match direction {
                Side::Down => {
                    self.vy = self.vy.min(0.0);
                }
                Side::Up => {
                    self.vy = self.vy.max(0.0);
                }
                Side::Left => {
                    self.vx = self.vx.min(0.0);
                }
                Side::Right => {
                    self.vx = self.vx.max(0.0);
                }
            },
            CollisionType::CreatureC => {}
            _ => {}
        }
    }

    fn is_moving(&self) -> bool {
        true
    }
}

