mod app;
mod planet;
mod simulation;
mod ui;

#[macroquad::main("Système Solaire - Rust")]
async fn main() {
    app::run().await;
}
