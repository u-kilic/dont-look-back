use crate::{
    entity::{
        collision::{
            Collidable,
            CollisionType::{self},
        },
        destroyable::Destroyable,
        hitbox::{Hitbox, Side, hbox_from},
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
    pos: Position,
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
    Coin,
}

#[allow(dead_code)]
impl ItemDrop {
    pub fn new(x: XGame, y: YGame, item_type: Item) -> Self {
        ItemDrop {
            pos: Position::new(x, y),
            item_type,
            destroyed: false,
        }
    }
}

impl Collidable for ItemDrop {
    fn get_hitbox(&self) -> Hitbox {
        hbox_from(self.pos, ITEM_DROP_WIDTH, ITEM_DROP_LENGTH)
    }

    fn collision_type(&self) -> super::collision::CollisionType {
        CollisionType::ItemC(self.item_type)
    }

    fn on_collision(
        &mut self,
        collider: super::collision::CollisionType,
        direction: super::hitbox::Side,
    ) {
        #[allow(clippy::collapsible_match)]
        match collider {
            CollisionType::PlayerC => {
                self.destroy();
            }

            CollisionType::TileC(hbox) => {
                if direction == Side::Up {
                    self.pos.set_y(hbox.y_max);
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
