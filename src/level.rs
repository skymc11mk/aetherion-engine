//! A level is a grid of blocks plus the player's start cell.
use crate::{Entity, Scene};
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq)]
pub struct Level {
    pub spawn: (i32, i32),
    pub blocks: BTreeSet<(i32, i32)>,
}

impl Default for Level {
    fn default() -> Self {
        Self { spawn: (4, 10), blocks: (0..10).map(|x| (x, 16)).collect() }
    }
}

impl Level {
    pub fn to_text(&self) -> String {
        let mut s = format!("player {} {}\n", self.spawn.0, self.spawn.1);
        for (x, y) in &self.blocks {
            s.push_str(&format!("block {x} {y}\n"));
        }
        s
    }

    pub fn from_text(text: &str) -> Self {
        let mut level = Self { spawn: (4, 10), blocks: BTreeSet::new() };
        for line in text.lines() {
            let mut p = line.split_whitespace();
            let kind = p.next();
            let x = p.next().and_then(|v| v.parse().ok());
            let y = p.next().and_then(|v| v.parse().ok());
            if let (Some(x), Some(y)) = (x, y) {
                match kind {
                    Some("player") => level.spawn = (x, y),
                    Some("block") => {
                        level.blocks.insert((x, y));
                    }
                    _ => {}
                }
            }
        }
        level
    }

    /// The player is always the first entity.
    pub fn scene(&self) -> Scene {
        let mut scene = Scene { gravity: 30.0, ..Default::default() };
        let (px, py) = self.spawn;
        scene.entities.push(Entity::new("player", px as f32, py as f32, 1.0, 1.0, false));
        for &(x, y) in &self.blocks {
            scene.entities.push(Entity::new("block", x as f32, y as f32, 1.0, 1.0, true));
        }
        scene
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_and_load() {
        let level = Level::default();
        assert_eq!(Level::from_text(&level.to_text()), level);
    }
}
