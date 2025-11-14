use crate::planet::Planet;
use macroquad::prelude::*;

pub struct Simulation {
    pub planets: Vec<Planet>,
    pub center: Vec2,
}

impl Simulation {
    pub fn new() -> Self {
        let center = vec2(screen_width() / 2.0, screen_height() / 2.0);
        let mut planets = Vec::new();
        planets.push(Planet::new("Soleil", YELLOW, 30.0, 0.0, 0.0, center));
        Self { planets, center }
    }

    pub fn add_planet(
        &mut self,
        name: &str,
        color: Color,
        radius: f32,
        orbit_radius: f32,
        angular_speed: f32,
    ) {
        self.planets.push(Planet::new(
            name,
            color,
            radius,
            orbit_radius,
            angular_speed,
            self.center,
        ));
    }

    pub fn update(&mut self, dt: f32) {
        for planet in &mut self.planets {
            planet.update(dt);
        }
    }

    pub fn draw(&self) {
        for planet in &self.planets {
            planet.draw();
        }
    }
}
