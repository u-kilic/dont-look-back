use std::collections::HashMap;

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
const ITEM_FALL_SPEED: YGame = 10.0; // I presume this needs no accelaration or variety between items
const ITEM_DROP_WIDTH: XGame = 40.0;
const ITEM_DROP_LENGTH: YGame = 40.0;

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
    InvincibilityPotion,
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

// This is for the inventory usables, the on_collision of player handles the rest
#[allow(dead_code)]
pub fn use_item(item: Item, level: &mut Level) {
    level.player.inventory.remove_item(item);
    match item {
        Item::GravPotion => {}
        Item::InvincibilityPotion => {}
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

pub struct Inventory {
    item_map: HashMap<Item, i8>,
}

impl Inventory {
    pub fn new() -> Self {
        let mut inv: HashMap<Item, i8> = HashMap::with_capacity(4);
        inv.insert(Item::GravPotion, 0); // all new inventory-held items must be inserted here
        inv.insert(Item::InvincibilityPotion, 0);
        Inventory { item_map: inv }
    }

    pub fn add_item(&mut self, item: Item) {
        if let Some(x) = self.item_map.get_mut(&item) {
            *x += 1;
        }
    }

    pub fn remove_item(&mut self, item: Item) {
        if let Some(x) = self.item_map.get_mut(&item) {
            *x -= 1;
        }
    }
}
