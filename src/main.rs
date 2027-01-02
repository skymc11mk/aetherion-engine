use aetherion_engine::{level::{Kind, Level}, Entity, Scene};
use macroquad::prelude::*;

#[cfg(target_os = "android")]
const DIR: &str = "/data/data/com.skymc.aetherion/files";
#[cfg(not(target_os = "android"))]
const DIR: &str = ".";

struct Game {
    scene: Scene,
    coins: Vec<(i32, i32)>,
    dirs: Vec<f32>,
    speed: i32,
    jump: i32,
}

impl Game {
    fn new(level: &Level) -> Self {
        Self {
            speed: level.speed,
            jump: level.jump,
            scene: level.scene(),
            coins: level.cells_of(Kind::Coin).collect(),
            dirs: level.cells_of(Kind::Enemy).map(|_| -1.0).collect(),
        }
    }
}

fn slot_path(slot: usize) -> String {
    if slot == 1 {
        format!("{DIR}/level.txt")
    } else {
        format!("{DIR}/level{slot}.txt")
    }
}

fn load(slot: usize) -> Level {
    std::fs::read_to_string(slot_path(slot))
        .map(|t| Level::from_text(&t))
        .unwrap_or_default()
}

fn save(slot: usize, level: &Level) -> bool {
    std::fs::create_dir_all(DIR).is_ok() && std::fs::write(slot_path(slot), level.to_text()).is_ok()
}

fn color(k: Kind) -> Color {
    match k {
        Kind::Block => GRAY,
        Kind::Player => GOLD,
        Kind::Coin => YELLOW,
        Kind::Enemy => RED,
        Kind::Goal => GREEN,
    }
}

fn draw_cell(k: Kind, x: f32, y: f32, u: f32) {
    if k == Kind::Coin {
        draw_circle(x + u / 2.0, y + u / 2.0, u * 0.3, color(k));
    } else {
        draw_rectangle(x, y, u, u, color(k));
    }
}

fn button(col: usize, row: usize, label: &str, active: bool) -> bool {
    let w = screen_width() / 4.0;
    let h = w * 0.5;
    let r = Rect::new(col as f32 * w + 4.0, 50.0 + row as f32 * (h + 6.0), w - 8.0, h);
    draw_rectangle(r.x, r.y, r.w, r.h, if active { ORANGE } else { DARKGRAY });
    draw_text(label, r.x + 10.0, r.y + r.h * 0.65, w * 0.2, WHITE);
    is_mouse_button_pressed(MouseButton::Left) && r.contains(mouse_position().into())
}

#[macroquad::main("Aetherion Engine")]
async fn main() {
    let mut slot = 1;
    let mut level = load(slot);
    let mut game: Option<Game> = None;
    let mut tool = 0;
    let mut cam = 0.0_f32;
    let mut confirm_clear = false;
    let mut message = String::from("Tap the grid to build");

    loop {
        let u = screen_width() / 10.0;
        let top = 50.0 + 3.0 * (screen_width() / 8.0 + 6.0);
        clear_background(Color::from_rgba(12, 12, 28, 255));

        if let Some(g) = &mut game {
            let (mut dir, mut jump) = (0.0, false);
            for t in touches() {
                if t.position.y < top {
                } else if t.position.y < screen_height() / 2.0 {
                    jump = true;
                } else if t.position.x < screen_width() / 2.0 {
                    dir = -1.0;
                } else {
                    dir = 1.0;
                }
            }
            let p = &mut g.scene.entities[0];
            p.vx = dir * g.speed as f32;
            if jump && p.vy == 0.0 {
                p.vy = -(g.jump as f32);
            }
            for (i, d) in g.dirs.iter().enumerate() {
                g.scene.entities[i + 1].vx = *d * 2.0;
            }
            g.scene.step(get_frame_time().min(1.0 / 30.0));
            for (i, d) in g.dirs.iter_mut().enumerate() {
                if g.scene.entities[i + 1].vx == 0.0 {
                    *d = -*d;
                }
            }

            let p: Entity = g.scene.entities[0].clone();
            let touching = |(x, y): (i32, i32)| {
                (p.x - x as f32).abs() < 0.8 && (p.y - y as f32).abs() < 0.8
            };
            let before = g.coins.len();
            g.coins.retain(|c| !touching(*c));
            let taken = (before - g.coins.len()) as i32;
            match level.coin_rule {
                1 => g.speed += taken,
                2 => g.jump += taken,
                _ => {}
            }
            // Landing on an enemy from above
            if level.stomp == 1 && p.vy > 0.0 {
                let found = (0..g.dirs.len()).find(|&i| {
                    let e = &g.scene.entities[i + 1];
                    p.overlaps(e) && p.y < e.y - 0.3
                });
                if let Some(i) = found {
                    g.dirs.remove(i);
                    g.scene.entities.remove(i + 1);
                    g.scene.entities[0].vy = -10.0;
                }
            }
            let hit = g.scene.entities[1..=g.dirs.len()].iter().any(|e| p.overlaps(e));
            let won = g.coins.is_empty() && level.cells_of(Kind::Goal).any(touching);
            message = format!("Coins left: {}", g.coins.len());

            cam = (p.x - 4.5).max(0.0);
            for (x, y) in level.cells_of(Kind::Goal) {
                draw_cell(Kind::Goal, (x as f32 - cam) * u, y as f32 * u, u);
            }
            for &(x, y) in &g.coins {
                draw_cell(Kind::Coin, (x as f32 - cam) * u, y as f32 * u, u);
            }
            for e in &g.scene.entities {
                let k = match e.name.as_str() {
                    "player" => Kind::Player,
                    "enemy" => Kind::Enemy,
                    _ => Kind::Block,
                };
                draw_cell(k, (e.x - cam) * u, e.y * u, u);
            }

            if won {
                message = String::from("YOU WIN!");
                game = None;
                cam = 0.0;
            } else if hit || p.y > 40.0 {
                *g = Game::new(&level);
            }
        } else {
            let (mx, my) = mouse_position();
            if is_mouse_button_pressed(MouseButton::Left) && my > top {
                let cell = ((mx / u + cam).floor() as i32, (my / u).floor() as i32);
                level.toggle(cell, Kind::ALL[tool]);
                confirm_clear = false;
                message = String::from("Not saved yet");
            }
            let off = cam.fract() * u;
            for i in 0..=11 {
                let x = i as f32 * u - off;
                draw_line(x, 0.0, x, screen_height(), 1.0, DARKGRAY);
            }
            for j in 0..(screen_height() / u) as i32 + 1 {
                draw_line(0.0, j as f32 * u, screen_width(), j as f32 * u, 1.0, DARKGRAY);
            }
            for (&(x, y), &k) in &level.cells {
                draw_cell(k, (x as f32 - cam) * u, y as f32 * u, u);
            }
        }

        draw_rectangle(0.0, screen_height() - u, screen_width(), u, BLACK);
        draw_text(&message, 10.0, screen_height() - u * 0.3, u * 0.45, SKYBLUE);

        let running = game.is_some();
        if button(0, 0, if running { "STOP" } else { "PLAY" }, running) {
            game = if running { None } else { Some(Game::new(&level)) };
            message = String::from(if running { "Edit mode" } else { "Go!" });
            cam = 0.0;
        }
        if !running {
            if button(1, 0, Kind::ALL[tool].name(), true) {
                tool = (tool + 1) % Kind::ALL.len();
            }
            if button(2, 0, "SAVE", false) {
                let ok = save(slot, &level);
                message = String::from(if ok { "Saved" } else { "Save failed" });
            }
            if button(3, 0, if confirm_clear { "SURE?" } else { "CLEAR" }, confirm_clear) {
                if confirm_clear {
                    level.cells.clear();
                }
                confirm_clear = !confirm_clear;
            }
            if button(0, 1, "<", false) {
                cam = (cam - 5.0).max(0.0);
            }
            if button(1, 1, ">", false) {
                cam += 5.0;
            }
            if button(2, 1, &format!("SPD {}", level.speed), false) {
                level.speed = if level.speed >= 9 { 3 } else { level.speed + 1 };
            }
            if button(3, 1, &format!("JMP {}", level.jump), false) {
                level.jump = if level.jump >= 19 { 11 } else { level.jump + 2 };
            }
        }
        if game.is_none() {
            if button(0, 2, &format!("LVL {slot}"), false) {
                // Saves the level you leave, then opens the next one
                if save(slot, &level) {
                    slot = slot % 5 + 1;
                    level = load(slot);
                    cam = 0.0;
                    message = format!("Level {slot}");
                } else {
                    message = String::from("Save failed");
                }
            }
            let rule = ["COIN:-", "COIN:SPD", "COIN:JMP"][level.coin_rule.clamp(0, 2) as usize];
            if button(1, 2, rule, level.coin_rule != 0) {
                level.coin_rule = (level.coin_rule + 1) % 3;
            }
            if button(2, 2, "STOMP", level.stomp == 1) {
                level.stomp = 1 - level.stomp;
            }
        }
        next_frame().await
    }
}
