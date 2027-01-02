#[allow(unused_imports)]
use serde::{Deserialize, Serialize};
use serde_json::from_str;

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
    #[allow(dead_code)]
    pub fn load_from_file(_text: &str) -> Self {
        from_str(_text).expect("User info failed to parse")
    }
    pub fn add_coin(&mut self) {
        self.coins += 1;
    }
}
