use std::collections::HashMap;

use super::item::ItemDrop;
use crate::{
    entity::{
        collision::{Collidable, CollisionType},
        hitbox::{Hitbox, Side, hbox_from},
        item::Item,
    },
    game::map::position::{Position, XGame, YGame},
};

use ggez::{
    Context, GameResult,
    graphics::{self, Canvas, Color, DrawMode, Mesh, Rect},
};

use crate::input::input_manager::InputManager;
use crate::input::input_manager::{
    Action::{Crouch, Jump, LookBack, Shoot},
    HorizontalDirection,
};

const MAX_HP: i8 = 3;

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
    hitbox: Hitbox,
    health: i8,
    notes: i8,
    current_item: Option<ItemDrop>,

    state: State,
    position: Position,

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

    facing_right: bool,
    //coyote_timer
    //jump_buffer_timer
    destroyed: bool,
    pub inventory: HashMap<Item, i8>,
}

#[allow(dead_code)]
impl Player {
    pub fn new() -> Self {
        let mut inv: HashMap<Item, i8> = HashMap::with_capacity(4);
        inv.insert(Item::GravPotion, 0);

        Self {
            //sprites: SpriteManager::new(),
            hitbox: Hitbox::new(0.0, 0.0, 0.0, 0.0),
            health: 3,
            notes: 0,
            current_item: None,
            state: State::InAir,
            position: Position::new(0.0, 0.0),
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
            destroyed: false,
            inventory: inv,
        }
    }

    pub fn spawn_new(spawn: Position, gravity: f32) -> Self {
        let mut inv: HashMap<Item, i8> = HashMap::with_capacity(4);
        inv.insert(Item::GravPotion, 0);

        Self {
            //sprites: SpriteManager::new(),
            hitbox: Hitbox::new(0.0, 0.0, 0.0, 0.0),
            health: 3,
            notes: 0,
            current_item: None,
            state: State::InAir,
            position: spawn,
            width: 40.0,
            height: 100.0,
            vx: 0.0,
            vy: 0.0,
            jump_force: 40.0,
            max_speed: 10.0,
            acceleration: 5.0, //what happens if I make a turn switch?
            turning_acceleration: 2.0,
            friction: 5.0, //acc and friction should be 25 to 50 percent of max speed
            gravity,
            facing_right: true,
            destroyed: false,
            inventory: inv,
        }
    }

    pub fn position(&self) -> Position {
        self.position
    }

    pub fn update(&mut self, window_height: f32, window_width: f32, im: &InputManager) {
        //check pause in main
        //last_horizontal_input returns Left, Right or Idle
        self.handle_horizontal_movement(im.last_horizontal_input());

        self.handle_jumps(im);

        self.handle_actions(im);

        self.apply_gravity();

        self.update_positions();

        //also updates grounded state for now
        self.resolve_ground_collision(window_height);

        self.resolve_wall_collision(0.0, window_width - self.width);
    }

    pub fn draw(&self, ctx: &mut Context, canvas: &mut Canvas) -> GameResult {
        let body_rect = Rect::new(
            self.position.x(),
            self.position.y(),
            self.width,
            self.height,
        );
        let body_mesh = Mesh::new_rectangle(ctx, DrawMode::fill(), body_rect, Color::BLUE)?;

        canvas.draw(&body_mesh, graphics::DrawParam::default());
        Ok(())
    }

    fn handle_horizontal_movement(&mut self, direction: HorizontalDirection) {
        match direction {
            HorizontalDirection::Right => self.run_horizontally(1.0),
            HorizontalDirection::Left => self.run_horizontally(-1.0),
            HorizontalDirection::Idle => self.stop_moving(),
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

    fn handle_jumps(&mut self, im: &InputManager) {
        if im.is_just_pressed(Jump) {
            self.jump();
        }
        if im.is_just_released(Jump) && self.vy < 0.0 {
            //reduce jump height
            self.vy *= 0.5;
        }
    }

    fn jump(&mut self) {
        if self.state == State::OnGround {
            self.vy = -self.jump_force;
            self.state = State::InAir;
        }
    }

    fn handle_actions(&mut self, im: &InputManager) {
        if im.is_just_pressed(Crouch) {
            //TODO
        }
        if im.is_just_pressed(Shoot) {
            //TODO
        }
        if im.is_just_pressed(LookBack) {
            self.look_back();
        }
    }

    fn look_back(&mut self) {
        self.facing_right = false;
    }

    fn apply_gravity(&mut self) {
        // now the default gravity input is 1.0 radther than a random number
        let applied_gravity = 3.0 * self.gravity;
        let current_gravity: f32 = if self.vy > 0.0 {
            applied_gravity * 1.5 //its common that characters fall faster, than they rise
        } else {
            applied_gravity
        };
        self.vy += current_gravity;
    }

    fn update_positions(&mut self) {
        self.position.move_by(self.vx, self.vy);
    }

    fn resolve_ground_collision(&mut self, window_height: f32) {
        let y_bound = window_height - self.height;
        if self.position.y() >= y_bound && self.vy >= 0.0 {
            self.position.set_y(y_bound);
            self.vy = 0.0;
            self.state = State::OnGround;
        } else {
            self.state = State::InAir;
        }
    }

    fn resolve_wall_collision(&mut self, left_border: f32, right_border: f32) {
        let x = self.position.x();
        let x_clamped = x.clamp(left_border, right_border);

        if x != x_clamped {
            self.position.set_x(x_clamped);
            self.vx = 0.0;
        }
    }

    pub fn update_health(&mut self, delta_hp: i8) {
        self.health = (self.health + delta_hp).clamp(0, MAX_HP);
        if self.health <= 0 {
            // TODO: add check for death
        }
    }
}

impl Collidable for Player {
    fn get_hitbox(&self) -> Hitbox {
        hbox_from(self.position, self.width, self.height)
    }

    fn collision_type(&self) -> CollisionType {
        CollisionType::PlayerC
    }

    fn on_collision(&mut self, collider: CollisionType, direction: Side) {
        match collider {
            CollisionType::TileC(hbox) => match direction {
                Side::Down => {
                    self.vy = self.vy.min(0.0);
                    self.position
                        .move_by(0.0, self.position.y() + self.height - hbox.y_max); // Verify
                }
                Side::Up => {
                    self.vy = self.vy.max(0.0); // TODO: other edges of the hbox
                }
                Side::Left => {
                    self.vx = self.vx.min(0.0);
                }
                Side::Right => {
                    self.vx = self.vx.max(0.0);
                }
            },
            CollisionType::CreatureC => {
                //TODO damage, invulnerability frames, also death
            }
            CollisionType::ItemC(item) => match item {
                Item::Note => {}
                Item::HealthHeart => {
                    self.update_health(3);
                }
                Item::GravPotion => {}
                _ => {}
            },
            _ => {}
        }
    }
}
