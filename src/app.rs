use crate::simulation::Simulation;
use crate::ui::UiManager;
use egui_macroquad;
use macroquad::prelude::*;

pub struct App {
    simulation: Simulation,
    ui_manager: UiManager,
}

impl App {
    pub fn new() -> Self {
        let simulation = Simulation::new();
        let ui_manager = UiManager::new();
        Self {
            simulation,
            ui_manager,
        }
    }

    pub async fn run(&mut self) {
        loop {
            clear_background(BLACK);

            self.simulation.update(get_frame_time());
            self.simulation.draw();

            self.ui_manager.render(&mut self.simulation);

            egui_macroquad::draw();

            next_frame().await;
        }
    }
}

pub async fn run() {
    let mut app = App::new();
    app.run().await;
}
