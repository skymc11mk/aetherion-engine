use aetherion_engine::{level::Level, Scene};
use macroquad::prelude::*;

#[cfg(target_os = "android")]
const DIR: &str = "/data/data/com.skymc.aetherion/files";
#[cfg(not(target_os = "android"))]
const DIR: &str = ".";

fn button(i: usize, label: &str, active: bool) -> bool {
    let w = screen_width() / 4.0;
    let r = Rect::new(i as f32 * w + 4.0, 50.0, w - 8.0, w * 0.55);
    draw_rectangle(r.x, r.y, r.w, r.h, if active { ORANGE } else { DARKGRAY });
    draw_text(label, r.x + 12.0, r.y + r.h * 0.62, w * 0.22, WHITE);
    is_mouse_button_pressed(MouseButton::Left) && r.contains(mouse_position().into())
}

#[macroquad::main("Aetherion Engine")]
async fn main() {
    let path = format!("{DIR}/level.txt");
    let mut level = std::fs::read_to_string(&path)
        .map(|t| Level::from_text(&t))
        .unwrap_or_default();
    let mut playing: Option<Scene> = None;
    let mut place_player = false;
    let mut message = "Tap the grid to add or remove blocks";

    loop {
        let unit = screen_width() / 10.0;
        let top = 50.0 + screen_width() / 4.0 * 0.55 + 10.0;
        clear_background(Color::from_rgba(12, 12, 28, 255));

        if let Some(scene) = &mut playing {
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
            let p = &mut scene.entities[0];
            p.vx = dir * 5.0;
            if jump && p.vy == 0.0 {
                p.vy = -15.0;
            }
            scene.step(get_frame_time().min(1.0 / 30.0));
            let p = &mut scene.entities[0];
            if p.y > 40.0 {
                (p.x, p.y, p.vy) = (level.spawn.0 as f32, level.spawn.1 as f32, 0.0);
            }
            for e in &scene.entities {
                let color = if e.is_static { GRAY } else { GOLD };
                draw_rectangle(e.x * unit, e.y * unit, e.w * unit, e.h * unit, color);
            }
        } else {
            let (mx, my) = mouse_position();
            if is_mouse_button_pressed(MouseButton::Left) && my > top {
                let cell = ((mx / unit).floor() as i32, (my / unit).floor() as i32);
                if place_player {
                    level.blocks.remove(&cell);
                    level.spawn = cell;
                } else if cell != level.spawn && !level.blocks.remove(&cell) {
                    level.blocks.insert(cell);
                }
                message = "Not saved yet";
            }
            for i in 0..=10 {
                draw_line(i as f32 * unit, 0.0, i as f32 * unit, screen_height(), 1.0, DARKGRAY);
            }
            for j in 0..(screen_height() / unit) as i32 + 1 {
                draw_line(0.0, j as f32 * unit, screen_width(), j as f32 * unit, 1.0, DARKGRAY);
            }
            for &(x, y) in &level.blocks {
                draw_rectangle(x as f32 * unit, y as f32 * unit, unit, unit, GRAY);
            }
            let (x, y) = level.spawn;
            draw_rectangle(x as f32 * unit, y as f32 * unit, unit, unit, GOLD);
        }

        let running = playing.is_some();
        if button(0, if running { "STOP" } else { "PLAY" }, running) {
            playing = if running { None } else { Some(level.scene()) };
        }
        if !running {
            if button(1, if place_player { "PLAYER" } else { "BLOCK" }, place_player) {
                place_player = !place_player;
            }
            if button(2, "SAVE", false) {
                let ok = std::fs::create_dir_all(DIR).is_ok()
                    && std::fs::write(&path, level.to_text()).is_ok();
                message = if ok { "Saved" } else { "Save failed" };
            }
            if button(3, "CLEAR", false) {
                level.blocks.clear();
                message = "Cleared";
            }
            draw_text(message, 10.0, screen_height() - 20.0, unit * 0.45, SKYBLUE);
        }
        next_frame().await
    }
}
