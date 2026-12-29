#[allow(dead_code)]
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum GameState {
    Playing,
    MainMenu,
    GamePaused,
    GameOver,
    WonLevel,
    CutScene,
}
