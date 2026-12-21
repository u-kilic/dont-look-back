use crate::{
    entity::{
        destroyable::Destroyable,
        hitbox::{
            Collidable,
            CollisionType::{self},
            Hitbox, Side,
        },
    },
    game::{
        level::Level,
        map::position::{Position, XGame, YGame},
    },
};

#[allow(dead_code)]
const ITEM_FALL_SPEED: YGame = 40.0; // I presume this needs no accelaration or variety between items
const ITEM_DROP_WIDTH: XGame = 64.0;
const ITEM_DROP_LENGTH: YGame = 64.0;

#[allow(dead_code)]
pub struct ItemDrop {
    //sprite: SpriteManager
    hitbox: Hitbox,
    position: Position,
    item_type: Item,
    destroyed: bool,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Item {
    // Item contains both things that can be used later and things that immediately trigger on pickup right now
    HealthHeart,
    Note,
    GravPotion,
    Sth,
}

#[allow(dead_code)]
impl ItemDrop {
    pub fn new(x: XGame, y: YGame, item_type: Item) -> Self {
        ItemDrop {
            hitbox: Hitbox::new(x, x + ITEM_DROP_WIDTH, y, y + ITEM_DROP_LENGTH),
            position: Position::new(x, y),
            item_type,
            destroyed: false,
        }
    }
}

impl Collidable for ItemDrop {
    fn get_hitbox(&self) -> &Hitbox {
        &self.hitbox
    }

    fn get_hitbox_mut(&mut self) -> &mut Hitbox {
        &mut self.hitbox
    }

    fn collision_type(&self) -> super::hitbox::CollisionType {
        CollisionType::ItemC(self.item_type)
    }

    fn is_moving(&self) -> bool {
        true
    }

    fn on_collision(
        &mut self,
        collider: super::hitbox::CollisionType,
        direction: super::hitbox::Side,
    ) {
        #[allow(clippy::collapsible_match)]
        match collider {
            CollisionType::PlayerC => {
                self.destroy();
            }

            CollisionType::TileC(y) => {
                if direction == Side::Up {
                    self.position.set_y(y);
                }
            }
            _ => {}
        }
    }
}

#[allow(dead_code)]
pub fn use_item(item: Item, level: &mut Level) {
    match item {
        Item::HealthHeart => {
            level.player.update_health(1); // V: is this an inventory potion? how does inventory work?
        }
        Item::GravPotion => {}
        _ => {}
    }
}

impl Destroyable for ItemDrop {
    fn is_destroyed(&self) -> bool {
        self.destroyed
    }

    fn on_destroy(&self) {}

    fn set_destroy(&mut self, b: bool) {
        self.destroyed = b;
    }
}
