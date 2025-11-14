use crate::simulation::Simulation;
use egui_macroquad::egui;

pub fn show_edit_tab(ui: &mut egui::Ui, simulation: &mut Simulation) {
    ui.heading("Modifier une planète");

    if simulation.planets.len() <= 1 {
        ui.label("Aucune planète à modifier.");
        return;
    }

    for (_i, planet) in simulation.planets.iter_mut().enumerate().skip(1) {
        ui.collapsing(format!("🌍 {}", planet.name), |ui| {
            ui.add(egui::Slider::new(&mut planet.orbit_radius, 50.0..=300.0).text("Distance"));
            ui.add(
                egui::Slider::new(&mut planet.angular_speed, 0.1..=5.0).text("Vitesse orbitale"),
            );
            ui.add(egui::Slider::new(&mut planet.radius, 5.0..=30.0).text("Taille"));
        });
    }
}
