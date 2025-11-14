use crate::simulation::Simulation;
use egui_macroquad::egui;

mod add_planet;
mod edit_planet;

pub struct UiManager {
    current_tab: usize,
    add_state: add_planet::AddPlanetState,
}

impl UiManager {
    pub fn new() -> Self {
        Self {
            current_tab: 0,
            add_state: add_planet::AddPlanetState::default(),
        }
    }

    pub fn render(&mut self, simulation: &mut Simulation) {
        egui_macroquad::ui(|egui_ctx| {
            egui::Window::new("Contrôles")
                .default_pos([20.0, 20.0])
                .show(egui_ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut self.current_tab, 0, "➕ Ajouter");
                        ui.selectable_value(&mut self.current_tab, 1, "🔧 Modifier");
                    });

                    ui.separator();

                    match self.current_tab {
                        0 => add_planet::show_add_tab(ui, &mut self.add_state, simulation),
                        1 => edit_planet::show_edit_tab(ui, simulation),
                        _ => {}
                    }
                });
        });
    }
}
