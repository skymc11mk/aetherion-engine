//! A level: a grid of objects plus the player's settings.
use crate::{Entity, Scene};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    Block,
    Player,
    Coin,
    Enemy,
    Goal,
    Spike,
    Spring,
    Key,
    Door,
    Check,
}

impl Kind {
    pub const ALL: [Kind; 10] = [
        Kind::Block, Kind::Player, Kind::Coin, Kind::Enemy, Kind::Goal,
        Kind::Spike, Kind::Spring, Kind::Key, Kind::Door, Kind::Check,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Kind::Block => "block",
            Kind::Player => "player",
            Kind::Coin => "coin",
            Kind::Enemy => "enemy",
            Kind::Goal => "goal",
            Kind::Spike => "spike",
            Kind::Spring => "spring",
            Kind::Key => "key",
            Kind::Door => "door",
            Kind::Check => "flag",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Level {
    pub cells: BTreeMap<(i32, i32), Kind>,
    pub speed: i32,
    pub jump: i32,
    /// Rule when a coin is taken: 0 nothing, 1 faster, 2 higher jump
    pub coin_rule: i32,
    /// Rule: 1 means landing on an enemy removes it
    pub stomp: i32,
    /// Game HUD bits: 1 coins, 2 timer, 4 title
    pub ui: i32,
    /// Background: 0 night, 1 day, 2 lava
    pub theme: i32,
    /// Script blocks as (event, action)
    pub rules: Vec<(i32, i32)>,
}

impl Default for Level {
    fn default() -> Self {
        let mut cells: BTreeMap<_, _> = (0..40).map(|x| ((x, 16), Kind::Block)).collect();
        cells.insert((2, 15), Kind::Player);
        Self { cells, speed: 5, jump: 15, coin_rule: 0, stomp: 0, rules: Vec::new(), ui: 3, theme: 0 }
    }
}

impl Level {
    pub fn spawn(&self) -> (i32, i32) {
        self.cells.iter().find(|(_, k)| **k == Kind::Player).map_or((2, 10), |(c, _)| *c)
    }

    pub fn cells_of(&self, kind: Kind) -> impl Iterator<Item = (i32, i32)> + '_ {
        self.cells.iter().filter(move |(_, k)| **k == kind).map(|(c, _)| *c)
    }

    /// Tapping the same kind removes it. There is only one player.
    pub fn toggle(&mut self, cell: (i32, i32), kind: Kind) {
        if self.cells.get(&cell) == Some(&kind) {
            if kind != Kind::Player {
                self.cells.remove(&cell);
            }
            return;
        }
        if self.cells.get(&cell) == Some(&Kind::Player) {
            return;
        }
        if kind == Kind::Player {
            self.cells.retain(|_, k| *k != Kind::Player);
        }
        self.cells.insert(cell, kind);
    }

    pub fn to_text(&self) -> String {
        let mut s = format!(
            "speed {}\njump {}\ncoin {}\nstomp {}\n",
            self.speed, self.jump, self.coin_rule, self.stomp
        );
        s.push_str(&format!("ui {}\ntheme {}\n", self.ui, self.theme));
        for (e, a) in &self.rules {
            s.push_str(&format!("rule {e} {a}\n"));
        }
        for ((x, y), k) in &self.cells {
            s.push_str(&format!("{} {x} {y}\n", k.name()));
        }
        s
    }

    pub fn from_text(text: &str) -> Self {
        let mut level = Self { cells: BTreeMap::new(), speed: 5, jump: 15, coin_rule: 0, stomp: 0, rules: Vec::new(), ui: 3, theme: 0 };
        for line in text.lines() {
            let mut p = line.split_whitespace();
            let word = p.next().unwrap_or("");
            let a: Option<i32> = p.next().and_then(|v| v.parse().ok());
            let b: Option<i32> = p.next().and_then(|v| v.parse().ok());
            match (word, a, b) {
                ("speed", Some(v), _) => level.speed = v,
                ("coin", Some(v), None) => level.coin_rule = v,
                ("stomp", Some(v), None) => level.stomp = v,
                ("ui", Some(v), None) => level.ui = v,
                ("theme", Some(v), None) => level.theme = v,
                ("jump", Some(v), _) => level.jump = v,
                ("rule", Some(e), Some(a)) => level.rules.push((e, a)),
                (_, Some(x), Some(y)) => {
                    if let Some(k) = Kind::ALL.iter().find(|k| k.name() == word) {
                        level.cells.insert((x, y), *k);
                    }
                }
                _ => {}
            }
        }
        // Projects from the old coin button become a script block
        if level.coin_rule > 0 && level.rules.is_empty() {
            level.rules.push((1, if level.coin_rule == 1 { 0 } else { 2 }));
            level.coin_rule = 0;
        }
        level
    }

    /// Entity 0 is the player, followed by the enemies, then the blocks.
    pub fn scene(&self) -> Scene {
        let mut scene = Scene { gravity: 30.0, ..Default::default() };
        let make = |name: &str, (x, y): (i32, i32), fixed| {
            Entity::new(name, x as f32, y as f32, 1.0, 1.0, fixed)
        };
        scene.entities.push(make("player", self.spawn(), false));
        scene.entities.extend(self.cells_of(Kind::Enemy).map(|c| make("enemy", c, false)));
        scene.entities.extend(self.cells_of(Kind::Block).map(|c| make("block", c, true)));
        scene.entities.extend(self.cells_of(Kind::Door).map(|c| make("door", c, true)));
        scene
    }
}

pub const EVENT_WORDS: [&str; 4] = ["start", "coin", "jump", "stomp"];
pub const ACTION_WORDS: [&str; 6] = ["faster", "slower", "high_jump", "low_gravity", "bounce", "win"];

/// Script blocks written as text, one `on <event> <action>` per line.
pub fn to_code(rules: &[(i32, i32)]) -> String {
    rules
        .iter()
        .map(|&(e, a)| format!("on {} {}\n", EVENT_WORDS[e.clamp(0, 3) as usize], ACTION_WORDS[a.clamp(0, 5) as usize]))
        .collect()
}

pub fn parse_code(text: &str) -> Result<Vec<(i32, i32)>, String> {
    let mut rules = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.replace(':', " ");
        let words: Vec<&str> = line.split_whitespace().collect();
        if words.is_empty() {
            continue;
        }
        let fail = |why: &str| Err(format!("Line {}: {why}", n + 1));
        if words.len() != 3 || words[0] != "on" {
            return fail("write: on <event> <action>");
        }
        let Some(e) = EVENT_WORDS.iter().position(|w| *w == words[1]) else {
            return fail("unknown event (start, coin, jump, stomp)");
        };
        let Some(a) = ACTION_WORDS.iter().position(|w| *w == words[2]) else {
            return fail("unknown action");
        };
        if rules.len() == 6 {
            return fail("6 rules at most");
        }
        rules.push((e as i32, a as i32));
    }
    Ok(rules)
}

#[cfg(test)]
mod code_tests {
    use super::*;

    #[test]
    fn code_round_trip_and_errors() {
        let rules = vec![(1, 0), (2, 4)];
        assert_eq!(parse_code(&to_code(&rules)), Ok(rules));
        assert!(parse_code("on coin fly").unwrap_err().starts_with("Line 1"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_and_load() {
        let mut level = Level::default();
        level.toggle((5, 5), Kind::Coin);
        assert_eq!(Level::from_text(&level.to_text()), level);
    }
}
