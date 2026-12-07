use ggez::graphics::{Drawable, Image, ImageFormat};

# [allow(dead_code)]
#[derive(Clone)]
pub struct SpriteManager {
    //object that belongs to each creature
    animations: Vec<Vec<Sprite>>, //running is a vector of sprites, idle is another etc. just cycle through the vector
    current_anim: Vec<Sprite>,
    current_frame: Sprite,
}

# [allow(dead_code)]
#[derive(Clone)]
pub struct Sprite {
    //I boxed image because we might need to manipulate these somehow, idk
    image: Image,
    image_size: ImageFormat,
}

# [allow(dead_code)]
impl SpriteManager {
    pub fn new() -> Self {
        unimplemented!()
    }
}

impl Drawable for Sprite {
    fn draw(
        &self,
        canvas: &mut ggez::graphics::Canvas,
        param: impl Into<ggez::graphics::DrawParam>,
    ) {
        self.image.draw(canvas, param);
    }
    fn dimensions(
        &self,
        gfx: &impl ggez::context::Has<ggez::graphics::GraphicsContext>,
    ) -> ggez::graphics::Rect {
        self.image.dimensions(gfx)
    }
}

impl Drawable for SpriteManager {
    fn draw(
        &self,
        canvas: &mut ggez::graphics::Canvas,
        param: impl Into<ggez::graphics::DrawParam>,
    ) {
        self.current_frame.draw(canvas, param);
    }

    fn dimensions(
        &self,
        gfx: &impl ggez::context::Has<ggez::graphics::GraphicsContext>,
    ) -> ggez::graphics::Rect {
        self.current_frame.dimensions(gfx)
    }
}
