# [allow(dead_code)]
pub struct Menu {
    buttons: Vec<Button>,
    static_elements: Vec<MenuObject>,
}

# [allow(dead_code)]
pub struct Button {
    text: String,
    width: u64, // these should be relative to the screen size, but that means we need to come up with an abstract screen size to map the real screen size over to.
    length: u64,
    x: u64,
    y: u64,
}

pub struct MenuObject {}
