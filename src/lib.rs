//! Aetherion Engine core: entities, scene, gravity and collision.

#[derive(Debug, Clone)]
pub struct Entity {
    pub name: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub vx: f32,
    pub vy: f32,
    pub is_static: bool,
}

impl Entity {
    pub fn new(name: &str, x: f32, y: f32, w: f32, h: f32, is_static: bool) -> Self {
        Self { name: name.into(), x, y, w, h, vx: 0.0, vy: 0.0, is_static }
    }

    pub fn overlaps(&self, o: &Entity) -> bool {
        self.x < o.x + o.w && o.x < self.x + self.w && self.y < o.y + o.h && o.y < self.y + self.h
    }
}

/// Y points down. Gravity is in units per second squared.
#[derive(Default)]
pub struct Scene {
    pub entities: Vec<Entity>,
    pub gravity: f32,
}

impl Scene {
    pub fn step(&mut self, dt: f32) {
        let walls: Vec<Entity> = self.entities.iter().filter(|e| e.is_static).cloned().collect();
        for e in self.entities.iter_mut().filter(|e| !e.is_static) {
            e.vy += self.gravity * dt;

            e.x += e.vx * dt;
            for w in &walls {
                if e.overlaps(w) {
                    e.x = if e.vx > 0.0 { w.x - e.w } else { w.x + w.w };
                    e.vx = 0.0;
                }
            }

            e.y += e.vy * dt;
            for w in &walls {
                if e.overlaps(w) {
                    e.y = if e.vy > 0.0 { w.y - e.h } else { w.y + w.h };
                    e.vy = 0.0;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn player_lands_on_ground() {
        let mut s = Scene { gravity: 10.0, ..Default::default() };
        s.entities.push(Entity::new("player", 0.0, 0.0, 1.0, 1.0, false));
        s.entities.push(Entity::new("ground", -5.0, 5.0, 10.0, 1.0, true));
        for _ in 0..300 {
            s.step(1.0 / 60.0);
        }
        assert!((s.entities[0].y - 4.0).abs() < 0.001);
    }
}
pub mod i18n;
pub mod level;
