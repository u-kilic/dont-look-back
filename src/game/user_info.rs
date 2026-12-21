#[allow(unused_imports)]
use serde::{Deserialize, Serialize};

pub struct UserInfo {
    coins:u32,
}

impl UserInfo {
    pub fn new() -> Self {
        UserInfo { coins: 0 }
    }
    pub fn load_from_file(_text: &str) {
        unimplemented!()
    }
    pub fn add_coin(&mut self) {
        self.coins += 1;
    }
}