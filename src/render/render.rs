use ggez::graphics::{Canvas, Color};
use ggez::{Context, GameResult};
use ggez::graphics::{DrawMode, Mesh};


const Background: Color = Color::new(0.0, 0.0, 1.0, 0.5); // background color for the canvas




pub struct Player {
     pub coordinates: [f32; 2],
}

// player struct for testing purposes, will be removed later

pub struct Render;

impl Render {


    pub fn new() -> Self {
        Render
    }


        
 
    pub fn draw(&self, ctx: &mut Context, canvas: &mut Canvas, player: &Player) -> GameResult {
       
        
        let coordinates = player.coordinates;

        let circle = Mesh::new_circle(                 //test circle 
            ctx,
            DrawMode::fill(),
            [0.0, 0.0],
            50.0,
            0.2, 
            Color::RED,
        )?;
        

        //draws all defined object on canvas for one frame 
       
        canvas.draw(&circle, coordinates);
        canvas.draw(&circle, [700.0, 500.0]); //draws "player" for now with updating coordinates 

        Ok(())  
    }
}