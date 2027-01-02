#[allow(unused_imports)]
use serde::{Deserialize, Serialize};

// This is for persistent info across levels
#[allow(dead_code)]
#[derive(Debug, Serialize, Deserialize)]
pub struct UserInfo {
    coins: u32,
    highest_level: u32,
}

impl UserInfo {
    pub fn new() -> Self {
        UserInfo {
            coins: 0,
            highest_level: 0,
        }
    }

    pub fn add_coin(&mut self) {
        self.coins += 1;
    }
}
