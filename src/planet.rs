use macroquad::prelude::*;

/// Représente un corps céleste simple (planète, soleil, etc.)
pub struct Planet {
    pub name: String,
    pub color: Color,
    pub radius: f32,
    pub orbit_radius: f32,  // distance au centre (pour les planètes)
    pub angle: f32,         // angle actuel sur l'orbite
    pub angular_speed: f32, // vitesse de rotation (radians/sec)
    pub center: Vec2,       // position du centre d'orbite (ex: Soleil)
}

impl Planet {
    pub fn new(
        name: &str,
        color: Color,
        radius: f32,
        orbit_radius: f32,
        angular_speed: f32,
        center: Vec2,
    ) -> Self {
        Self {
            name: name.to_string(),
            color,
            radius,
            orbit_radius,
            angle: 0.0,
            angular_speed,
            center,
        }
    }

    /// Met à jour la position sur l'orbite
    pub fn update(&mut self, dt: f32) {
        self.angle += self.angular_speed * dt;
    }

    /// Calcule la position actuelle à partir de l'angle
    pub fn position(&self) -> Vec2 {
        vec2(
            self.center.x + self.orbit_radius * self.angle.cos(),
            self.center.y + self.orbit_radius * self.angle.sin(),
        )
    }

    /// Dessine la planète
    pub fn draw(&self) {
        let pos = self.position();
        draw_circle(pos.x, pos.y, self.radius, self.color);
    }
}
