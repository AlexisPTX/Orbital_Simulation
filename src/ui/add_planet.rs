use crate::simulation::Simulation;
use egui_macroquad::egui;
use macroquad::prelude::*;

pub struct AddPlanetState {
    pub name: String,
    pub orbit_radius: f32,
    pub speed: f32,
    pub size: f32,
    pub color: [f32; 3],
}

impl Default for AddPlanetState {
    fn default() -> Self {
        Self {
            name: "Nouvelle planète".to_string(),
            orbit_radius: 100.0,
            speed: 1.0,
            size: 10.0,
            color: [0.0, 1.0, 0.0],
        }
    }
}

pub fn show_add_tab(ui: &mut egui::Ui, state: &mut AddPlanetState, simulation: &mut Simulation) {
    ui.heading("Ajouter une planète");
    ui.label("Nom :");
    ui.text_edit_singleline(&mut state.name);

    ui.add(egui::Slider::new(&mut state.orbit_radius, 50.0..=300.0).text("Distance"));
    ui.add(egui::Slider::new(&mut state.speed, 0.1..=5.0).text("Vitesse orbitale"));
    ui.add(egui::Slider::new(&mut state.size, 5.0..=30.0).text("Taille"));
    ui.color_edit_button_rgb(&mut state.color);

    if ui.button("➕ Ajouter").clicked() {
        simulation.add_planet(
            &state.name,
            Color::new(state.color[0], state.color[1], state.color[2], 1.0),
            state.size,
            state.orbit_radius,
            state.speed,
        );

        // Réinitialiser les champs après ajout
        *state = AddPlanetState::default();
    }
}
