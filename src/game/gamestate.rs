#[allow(dead_code)]
#[derive(Debug, PartialEq, Eq)]
pub enum GameState {
    Playing,
    MainMenu,
    GamePaused,
    GameOver,
    WonLevel,
    CutScene,
}
