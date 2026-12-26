#[allow(dead_code)]
#[derive(Clone)]
pub enum GameState {
    Playing,
    MainMenu,
    GamePaused,
    GameOver,
    WonLevel,
    CutScene,
}
