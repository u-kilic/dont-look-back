use ggez::graphics::{Canvas, Color};
use ggez::{Context, GameResult};
use ggez::graphics::{DrawMode, Mesh};


const Background: Color = Color::new(0.0, 0.0, 1.0, 0.5);




pub struct Player {
     pub coordinates: [f32; 2],
}

pub struct Render;

impl Render {


    pub fn new() -> Self {
        Render
    }


        
 
    pub fn draw(&self, ctx: &mut Context, player: &Player) -> GameResult {
       
        
        let coordinates = player.coordinates;

        let circle = Mesh::new_circle(
            ctx,
            DrawMode::fill(),
            [0.0, 0.0],
            50.0,
            0.2, 
            Color::RED,
        )?;
        
        let mut canvas = Canvas::from_frame(ctx, Background);
        canvas.draw(&circle, coordinates);
        canvas.draw(&circle, [700.0, 500.0]);
        canvas.finish(ctx)


        

        

        

    
    }
}