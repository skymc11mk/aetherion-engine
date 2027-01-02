use aetherion_engine::{level::{Kind, Level}, Entity, Scene};
use macroquad::prelude::*;

#[cfg(target_os = "android")]
const DIR: &str = "/data/data/com.skymc.aetherion/files";
#[cfg(not(target_os = "android"))]
const DIR: &str = ".";

const PANEL: Color = Color::new(0.13, 0.13, 0.14, 1.0);
const BTN: Color = Color::new(0.22, 0.22, 0.24, 1.0);
const ACCENT: Color = Color::new(0.22, 0.45, 0.75, 1.0);

#[derive(PartialEq)]
enum Page { Projects, NewProject, Editor }

struct Game { scene: Scene, coins: Vec<(i32, i32)>, dirs: Vec<f32>, speed: i32, jump: i32 }

impl Game {
    fn new(l: &Level) -> Self {
        Self {
            scene: l.scene(),
            coins: l.cells_of(Kind::Coin).collect(),
            dirs: l.cells_of(Kind::Enemy).map(|_| -1.0).collect(),
            speed: l.speed,
            jump: l.jump,
        }
    }
}

fn file(name: &str) -> String { format!("{DIR}/projects/{name}.txt") }

fn save(name: &str, l: &Level) -> bool {
    std::fs::create_dir_all(format!("{DIR}/projects")).is_ok()
        && std::fs::write(file(name), l.to_text()).is_ok()
}

fn projects() -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(format!("{DIR}/projects"))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.file_name().to_str()?.strip_suffix(".txt").map(String::from))
        .collect();
    v.sort();
    v
}

/// Brings the five old levels in as projects, once.
fn migrate() {
    if !projects().is_empty() { return; }
    for i in 1..=5 {
        let n = if i == 1 { String::new() } else { i.to_string() };
        if let Ok(t) = std::fs::read_to_string(format!("{DIR}/level{n}.txt")) {
            save(&format!("LEVEL {i}"), &Level::from_text(&t));
        }
    }
}

thread_local! { static FONT: std::cell::OnceCell<Font> = std::cell::OnceCell::new(); }

fn label(s: &str, x: f32, y: f32, size: f32, c: Color) {
    FONT.with(|font| {
        draw_text_ex(s, x, y, TextParams { font: font.get(), font_size: (size * 0.85) as u16, color: c, ..Default::default() });
    });
}

fn round(r: Rect, c: Color) {
    let k = (r.h * 0.22).min(14.0);
    draw_rectangle(r.x + k, r.y, r.w - 2.0 * k, r.h, c);
    draw_rectangle(r.x, r.y + k, r.w, r.h - 2.0 * k, c);
    for (x, y) in [(r.x + k, r.y + k), (r.right() - k, r.y + k), (r.x + k, r.bottom() - k), (r.right() - k, r.bottom() - k)] {
        draw_circle(x, y, k, c);
    }
}

fn button(x: f32, y: f32, w: f32, h: f32, s: &str, on: bool) -> bool {
    let r = Rect::new(x + 2.0, y + 2.0, w - 4.0, h - 4.0);
    round(r, if on { ACCENT } else { BTN });
    let size = (r.h * 0.6).min(r.w * 1.5 / s.len().max(1) as f32);
    label(s, r.x + size * 0.3, r.y + r.h / 2.0 + size * 0.3, size, WHITE);
    is_mouse_button_pressed(MouseButton::Left) && r.contains(mouse_position().into())
}

fn color(k: Kind) -> Color {
    match k { Kind::Block => GRAY, Kind::Player => GOLD, Kind::Coin => YELLOW, Kind::Enemy => RED, Kind::Goal => GREEN }
}

fn draw_cell(k: Kind, x: f32, y: f32, z: f32) {
    if k == Kind::Coin {
        draw_circle(x + z / 2.0, y + z / 2.0, z * 0.3, color(k));
    } else {
        draw_rectangle(x, y, z, z, color(k));
    }
}

#[macroquad::main("Aetherion Engine")]
async fn main() {
    if let Ok(font) = load_ttf_font_from_bytes(include_bytes!("../assets/font.ttf")) {
        FONT.with(|f| { let _ = f.set(font); });
    }
    let mut undo: Option<Level> = None;
    let mut pinch: Option<(Vec2, f32)> = None;
    let mut gesture = false;
    migrate();
    let mut page = Page::Projects;
    let mut list = projects();
    let mut picked: Option<usize> = None;
    let mut confirm = false;
    let mut name = String::new();
    let mut level = Level::default();
    let mut game: Option<Game> = None;
    let (mut tool, mut kind) = (1, Kind::Block);
    let mut selected: Option<(i32, i32)> = None;
    let mut cam = vec2(0.0, 5.0);
    let mut zoom = 1.0_f32;
    let mut last = Vec2::ZERO;
    let mut status = "";

    loop {
        let (sw, sh) = (screen_width(), screen_height());
        let u = sh / 14.0;
        let mouse: Vec2 = mouse_position().into();
        clear_background(Color::new(0.09, 0.09, 0.1, 1.0));

        if get_time() < 1.8 {
            label("AETHERION ENGINE", sw / 2.0 - u * 4.6, sh / 2.0, u * 1.2, GOLD);
            label("SkyMC Studio", sw / 2.0 - u * 1.8, sh / 2.0 + u * 1.5, u * 0.8, SKYBLUE);
            next_frame().await;
            continue;
        }

        if page == Page::Projects {
            label("AETHERION ENGINE", u, u * 1.3, u, SKYBLUE);
            label("Projects", u, u * 2.4, u * 0.8, GRAY);
            for (i, p) in list.iter().enumerate().take(9) {
                if button(u, u * (3.0 + i as f32 * 1.15), sw * 0.65, u * 1.1, p, picked == Some(i)) {
                    picked = Some(i);
                    confirm = false;
                }
            }
            if list.is_empty() { label("No projects yet. Tap NEW.", u, u * 4.0, u * 0.7, GRAY); }
            let x = sw * 0.72;
            let bw = sw * 0.24;
            if button(x, u * 3.0, bw, u * 1.6, "+ NEW", false) {
                name.clear();
                page = Page::NewProject;
            }
            if let Some(p) = picked.and_then(|i| list.get(i)).cloned() {
                if button(x, u * 4.8, bw, u * 1.6, "OPEN", true) {
                    if let Ok(t) = std::fs::read_to_string(file(&p)) {
                        level = Level::from_text(&t);
                        name = p.clone();
                        selected = None;
                        cam = vec2(0.0, 5.0);
                        status = "";
                        page = Page::Editor;
                    }
                }
                if button(x, u * 8.4, bw, u * 1.6, "DUPLICATE", false) {
                    let copy = format!("{p} COPY");
                    if !list.contains(&copy) && std::fs::copy(file(&p), file(&copy)).is_ok() {
                        list = projects();
                        picked = None;
                    }
                }
                if button(x, u * 6.6, bw, u * 1.6, if confirm { "SURE?" } else { "DELETE" }, false) {
                    if confirm {
                        let _ = std::fs::remove_file(file(&p));
                        list = projects();
                        picked = None;
                    }
                    confirm = !confirm;
                }
            }
        } else if page == Page::NewProject {
            label("Project name:", u, u * 1.5, u, WHITE);
            label(&format!("{name}_"), u, u * 3.0, u * 1.2, SKYBLUE);
            let w = sw / 10.0;
            for (row, keys) in ["1234567890", "QWERTYUIOP", "ASDFGHJKL", "ZXCVBNM"].iter().enumerate() {
                for (i, c) in keys.chars().enumerate() {
                    if button(i as f32 * w, u * (4.0 + row as f32 * 1.7), w, u * 1.7, &c.to_string(), false) && name.len() < 18 {
                        name.push(c);
                    }
                }
            }
            let y = u * 11.0;
            if button(0.0, y, w * 2.5, u * 1.8, "CANCEL", false) { page = Page::Projects; }
            if button(w * 2.5, y, w * 3.5, u * 1.8, "SPACE", false) && !name.is_empty() { name.push(' '); }
            if button(w * 6.0, y, w * 1.5, u * 1.8, "DEL", false) { name.pop(); }
            let free = !name.trim().is_empty() && !list.iter().any(|p| p == name.trim());
            if button(w * 7.5, y, w * 2.5, u * 1.8, "CREATE", free) && free {
                name = name.trim().to_string();
                level = Level::default();
                save(&name, &level);
                list = projects();
                selected = None;
                cam = vec2(0.0, 5.0);
                status = "Created";
                page = Page::Editor;
            }
        } else if let Some(g) = &mut game {
            let z = sh / 14.0;
            let (mut dir, mut jump) = (0.0, false);
            for t in touches() {
                let p = t.position;
                if p.y < sh * 0.25 {
                } else if p.x > sw * 0.6 {
                    jump = true;
                } else if p.x < sw * 0.2 {
                    dir = -1.0;
                } else if p.x < sw * 0.4 {
                    dir = 1.0;
                }
            }
            let pl = &mut g.scene.entities[0];
            pl.vx = dir * g.speed as f32;
            if jump && pl.vy == 0.0 { pl.vy = -(g.jump as f32); }
            for (i, d) in g.dirs.iter().enumerate() { g.scene.entities[i + 1].vx = *d * 2.0; }
            g.scene.step(get_frame_time().min(1.0 / 30.0));
            for (i, d) in g.dirs.iter_mut().enumerate() {
                if g.scene.entities[i + 1].vx == 0.0 { *d = -*d; }
            }
            let p: Entity = g.scene.entities[0].clone();
            let touching = |(x, y): (i32, i32)| (p.x - x as f32).abs() < 0.8 && (p.y - y as f32).abs() < 0.8;
            let before = g.coins.len();
            g.coins.retain(|c| !touching(*c));
            let taken = (before - g.coins.len()) as i32;
            if level.coin_rule == 1 { g.speed += taken; }
            if level.coin_rule == 2 { g.jump += taken; }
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

            let off = vec2((p.x - sw / z / 2.0).max(0.0), p.y - 9.0);
            let at = |x: f32, y: f32| ((x - off.x) * z, (y - off.y) * z);
            for (x, y) in level.cells_of(Kind::Goal) {
                let (a, b) = at(x as f32, y as f32);
                draw_cell(Kind::Goal, a, b, z);
            }
            for &(x, y) in &g.coins {
                let (a, b) = at(x as f32, y as f32);
                draw_cell(Kind::Coin, a, b, z);
            }
            for e in &g.scene.entities {
                let k = match e.name.as_str() { "player" => Kind::Player, "enemy" => Kind::Enemy, _ => Kind::Block };
                let (a, b) = at(e.x, e.y);
                draw_cell(k, a, b, z);
            }
            for (x, s) in [(0.02, "<"), (0.22, ">"), (0.8, "JUMP")] {
                draw_rectangle(sw * x, sh - u * 3.0, sw * 0.16, u * 2.5, Color::new(1.0, 1.0, 1.0, 0.12));
                label(s, sw * x + u, sh - u * 1.5, u, WHITE);
            }
            label(&format!("Coins left: {}", g.coins.len()), u, u, u * 0.8, SKYBLUE);
            let stop = button(sw - u * 4.0, 0.0, u * 4.0, u * 1.5, "STOP", true);
            if won { status = "YOU WIN!"; } else if hit || p.y > 40.0 { *g = Game::new(&level); }
            if stop || won { game = None; }
        } else {
            let (left, right, top, bottom) = (sw * 0.19, sw * 0.77, u * 1.5, sh - u * 1.5);
            let view = Rect::new(left, top, right - left, bottom - top);
            let z = u * zoom;
            let on_zoom = mouse.x > right - u * 3.2 && mouse.y < top + u * 1.4;
            // Two fingers move and zoom the map, and undo what the first finger painted
            let fingers: Vec<Vec2> = touches()
                .iter()
                .filter(|t| !matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled))
                .map(|t| t.position)
                .collect();
            if fingers.is_empty() && !is_mouse_button_down(MouseButton::Left) {
                undo = None;
                gesture = false;
            } else if fingers.len() < 2 && !gesture && undo.is_none() {
                undo = Some(level.clone());
            }
            if fingers.len() >= 2 {
                if !gesture {
                    if let Some(old) = undo.take() { level = old; }
                    gesture = true;
                }
                let mid = (fingers[0] + fingers[1]) * 0.5;
                let dist = fingers[0].distance(fingers[1]).max(1.0);
                if let Some((old_mid, old_dist)) = pinch {
                    let origin = vec2(left, top);
                    let world = (old_mid - origin) / (u * zoom) + cam;
                    zoom = (zoom * dist / old_dist).clamp(0.4, 2.0);
                    cam = world - (mid - origin) / (u * zoom);
                }
                pinch = Some((mid, dist));
            } else {
                pinch = None;
            }
            let z = u * zoom;
            if !gesture && view.contains(mouse) && !on_zoom && is_mouse_button_down(MouseButton::Left) {
                let w = (mouse - vec2(left, top)) / z + cam;
                let cell = (w.x.floor() as i32, w.y.floor() as i32);
                if tool == 0 && is_mouse_button_pressed(MouseButton::Left) {
                    selected = level.cells.contains_key(&cell).then_some(cell);
                } else if tool == 1 && level.cells.get(&cell) != Some(&kind) {
                    level.toggle(cell, kind);
                    status = "Not saved";
                } else if tool == 2 && level.cells.get(&cell).is_some_and(|k| *k != Kind::Player) {
                    level.cells.remove(&cell);
                    status = "Not saved";
                } else if tool == 3 && !is_mouse_button_pressed(MouseButton::Left) {
                    cam -= (mouse - last) / z;
                }
            }
            last = mouse;

            let first = vec2(left - cam.x.rem_euclid(1.0) * z, top - cam.y.rem_euclid(1.0) * z);
            let line = Color::new(1.0, 1.0, 1.0, 0.08);
            for i in 0..=(view.w / z) as i32 + 1 {
                let x = first.x + i as f32 * z;
                draw_line(x, top, x, bottom, 1.0, line);
            }
            for j in 0..=(view.h / z) as i32 + 1 {
                let y = first.y + j as f32 * z;
                draw_line(left, y, right, y, 1.0, line);
            }
            for (&(x, y), &k) in &level.cells {
                draw_cell(k, left + (x as f32 - cam.x) * z, top + (y as f32 - cam.y) * z, z);
            }
            if let Some((x, y)) = selected {
                draw_rectangle_lines(left + (x as f32 - cam.x) * z, top + (y as f32 - cam.y) * z, z, z, 6.0, SKYBLUE);
            }

            // Panels are drawn over the edges of the scene
            draw_rectangle(0.0, 0.0, sw, top, PANEL);
            draw_rectangle(0.0, bottom, sw, sh - bottom, PANEL);
            draw_rectangle(0.0, top, left - 3.0, bottom - top, PANEL);
            draw_rectangle(right + 3.0, top, sw - right, bottom - top, PANEL);
            if button(right - u * 3.2, top, u * 1.6, u * 1.4, "-", false) { zoom = (zoom - 0.2).max(0.4); }
            if button(right - u * 1.6, top, u * 1.6, u * 1.4, "+", false) { zoom = (zoom + 0.2).min(2.0); }

            if button(0.0, 0.0, left, top, "< PROJECTS", false) {
                save(&name, &level);
                page = Page::Projects;
            }
            for (i, t) in ["SELECT", "PAINT", "ERASE", "HAND"].iter().enumerate() {
                if button(left + i as f32 * u * 2.6, 0.0, u * 2.6, top, t, tool == i) { tool = i; }
            }
            label(&format!("{name}  {status}"), left + u * 10.8, u, u * 0.55, GRAY);
            if button(sw - u * 6.0, 0.0, u * 3.0, top, "SAVE", false) {
                status = if save(&name, &level) { "Saved" } else { "Save failed" };
            }
            if button(sw - u * 3.0, 0.0, u * 3.0, top, "PLAY", true) { game = Some(Game::new(&level)); }

            label("SCENE", u * 0.3, top + u * 0.8, u * 0.7, SKYBLUE);
            let items: Vec<_> = level.cells.iter().filter(|(_, k)| **k != Kind::Block).map(|(c, k)| (*c, *k)).collect();
            for (i, (c, k)) in items.iter().enumerate().take(9) {
                if button(0.0, top + u * (1.2 + i as f32), left - 3.0, u, k.name(), selected == Some(*c)) {
                    selected = Some(*c);
                    cam = vec2(c.0 as f32, c.1 as f32) - vec2(view.w, view.h) / z / 2.0;
                }
            }

            let (x, w) = (right + 3.0, sw - right - 3.0);
            let row = |i: f32| top + u * (1.2 + i * 1.3);
            label("INSPECTOR", x + u * 0.3, top + u * 0.8, u * 0.7, SKYBLUE);
            if let Some((cx, cy)) = selected.filter(|c| level.cells.contains_key(c)) {
                let k = level.cells[&(cx, cy)];
                label(&format!("{}  X {cx}  Y {cy}", k.name()), x + 8.0, row(0.0) + u * 0.8, u * 0.6, WHITE);
                let h = w / 4.0;
                for (i, (s, dx, dy)) in [("<", -1, 0), (">", 1, 0), ("^", 0, -1), ("v", 0, 1)].iter().enumerate() {
                    let to = (cx + dx, cy + dy);
                    if button(x + i as f32 * h, row(1.0), h, u * 1.3, s, false) && !level.cells.contains_key(&to) {
                        level.cells.remove(&(cx, cy));
                        level.cells.insert(to, k);
                        selected = Some(to);
                    }
                }
                if k != Kind::Player && button(x, row(2.2), w, u * 1.2, "DELETE", false) {
                    level.cells.remove(&(cx, cy));
                }
                if button(x, row(3.4), w, u * 1.2, "DONE", false) { selected = None; }
            } else {
                if button(x, row(0.0), w, u * 1.2, &format!("SPEED {}", level.speed), false) {
                    level.speed = if level.speed >= 9 { 3 } else { level.speed + 1 };
                }
                if button(x, row(1.0), w, u * 1.2, &format!("JUMP {}", level.jump), false) {
                    level.jump = if level.jump >= 19 { 11 } else { level.jump + 2 };
                }
                let rule = ["COIN: -", "COIN: SPEED", "COIN: JUMP"][level.coin_rule.clamp(0, 2) as usize];
                if button(x, row(2.0), w, u * 1.2, rule, false) { level.coin_rule = (level.coin_rule + 1) % 3; }
                if button(x, row(3.0), w, u * 1.2, "STOMP", level.stomp == 1) { level.stomp = 1 - level.stomp; }
            }

            for (i, k) in Kind::ALL.iter().enumerate() {
                let bx = left + i as f32 * u * 3.0;
                if button(bx, bottom, u * 3.0, sh - bottom, k.name(), kind == *k) {
                    kind = *k;
                    tool = 1;
                }
                draw_rectangle(bx + u * 2.4, bottom + 6.0, u * 0.4, u * 0.4, color(*k));
            }
        }
        next_frame().await
    }
}
