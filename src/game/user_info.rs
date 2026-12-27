#[allow(unused_imports)]
use serde::{Deserialize, Serialize};

#[allow(dead_code)]
pub struct UserInfo {
    coins: u32,
}

impl UserInfo {
    pub fn new() -> Self {
        UserInfo { coins: 0 }
    }
    #[allow(dead_code)]
    pub fn load_from_file(_text: &str) -> Self {
        unimplemented!()
    }
    pub fn add_coin(&mut self) {
        self.coins += 1;
    }
}
