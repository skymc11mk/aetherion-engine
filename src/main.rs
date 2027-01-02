#![windows_subsystem = "windows"]
use aetherion_engine::{level::{parse_code, to_code, Kind, Level, ACTION_WORDS, EVENT_WORDS}, Entity, Scene};
use macroquad::audio::{load_sound_from_bytes, play_sound_once};
use macroquad::prelude::*;

#[cfg(target_os = "android")]
const DIR: &str = "/data/data/com.skymc.aetherion/files";
#[cfg(not(target_os = "android"))]
const DIR: &str = ".";

const PANEL: Color = Color::new(0.07, 0.08, 0.13, 1.0);
const BTN: Color = Color::new(0.12, 0.14, 0.22, 1.0);
const ACCENT: Color = Color::new(0.70, 0.48, 0.06, 1.0);

#[derive(PartialEq)]
enum Page { Projects, NewProject, Editor }

struct Game { scene: Scene, coins: Vec<(i32, i32)>, dirs: Vec<f32>, speed: i32, jump: i32, win: bool, keys: Vec<(i32, i32)>, respawn: Option<(i32, i32)>, time: f32, cam: Option<Vec2>, parts: Vec<(Vec2, Vec2, f32, Color)> }

impl Game {
    fn new(l: &Level) -> Self {
        let mut g = Self {
            win: false,
            keys: l.cells_of(Kind::Key).collect(),
            respawn: None,
            time: 0.0,
            cam: None,
            parts: Vec::new(),
            scene: l.scene(),
            coins: l.cells_of(Kind::Coin).collect(),
            dirs: l.cells_of(Kind::Enemy).map(|_| -1.0).collect(),
            speed: l.speed,
            jump: l.jump,
        };
        fire(&mut g, l, 0, 1);
        g
    }
}

const EVENTS: [&str; 4] = ["START", "COIN", "JUMP", "STOMP"];
const ACTIONS: [&str; 6] = ["FASTER", "SLOWER", "HIGH JUMP", "LOW GRAVITY", "BOUNCE", "WIN"];

fn fire(g: &mut Game, level: &Level, event: i32, times: i32) {
    for &(e, a) in &level.rules {
        if e != event { continue; }
        for _ in 0..times {
            match a {
                0 => g.speed += 1,
                1 => g.speed = (g.speed - 1).max(1),
                2 => g.jump += 1,
                3 => g.scene.gravity = (g.scene.gravity * 0.8).max(8.0),
                4 => g.scene.entities[0].vy = -12.0,
                _ => g.win = true,
            }
        }
    }
}

/// 0 select, 1 paint, 2 erase, 3 hand, 4 undo, 5 redo, 6 save, 7 play
fn icon(n: usize, x: f32, y: f32, s: f32) {
    match n {
        0 => draw_triangle(vec2(x, y), vec2(x, y + s), vec2(x + s * 0.75, y + s * 0.65), WHITE),
        1 => {
            draw_line(x + s, y, x + s * 0.35, y + s * 0.65, s * 0.2, WHITE);
            draw_circle(x + s * 0.25, y + s * 0.75, s * 0.22, GOLD);
        }
        2 => {
            draw_rectangle(x, y + s * 0.2, s, s * 0.6, PINK);
            draw_rectangle(x + s * 0.6, y + s * 0.2, s * 0.4, s * 0.6, WHITE);
        }
        4 | 5 => {
            let (tip, end, d) = if n == 4 { (x, x + s, 1.0) } else { (x + s, x, -1.0) };
            draw_line(tip + d * s * 0.3, y + s / 2.0, end, y + s / 2.0, s * 0.18, WHITE);
            draw_triangle(vec2(tip, y + s / 2.0), vec2(tip + d * s * 0.45, y + s * 0.1), vec2(tip + d * s * 0.45, y + s * 0.9), WHITE);
        }
        6 => {
            draw_rectangle(x, y, s, s, WHITE);
            draw_rectangle(x + s * 0.2, y, s * 0.6, s * 0.35, DARKGRAY);
            draw_rectangle(x + s * 0.2, y + s * 0.55, s * 0.6, s * 0.45, SKYBLUE);
        }
        7 => draw_triangle(vec2(x, y), vec2(x, y + s), vec2(x + s, y + s / 2.0), GREEN),
        _ => {
            draw_line(x, y + s / 2.0, x + s, y + s / 2.0, 3.0, WHITE);
            draw_line(x + s / 2.0, y, x + s / 2.0, y + s, 3.0, WHITE);
            draw_circle(x + s / 2.0, y + s / 2.0, s * 0.18, WHITE);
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
    round(r, if on { GOLD } else { Color::new(0.24, 0.29, 0.44, 1.0) });
    round(Rect::new(r.x + 2.0, r.y + 2.0, r.w - 4.0, r.h - 4.0), if on { ACCENT } else { BTN });
    let size = (r.h * 0.6).min(r.w * 1.5 / s.len().max(1) as f32);
    label(s, r.x + size * 0.3, r.y + r.h / 2.0 + size * 0.3, size, WHITE);
    is_mouse_button_pressed(MouseButton::Left) && r.contains(mouse_position().into())
}

/// Icon on top, small name under it, so they never overlap.
fn tool_button(x: f32, w: f32, h: f32, n: usize, text: &str, on: bool) -> bool {
    let hit = button(x, 0.0, w, h, "", on);
    let s = h * 0.38;
    icon(n, x + w / 2.0 - s / 2.0, h * 0.17, s);
    let size = h * 0.27;
    label(text, x + w / 2.0 - text.len() as f32 * size * 0.28, h * 0.84, size, WHITE);
    hit
}

/// A short sliding tone as a WAV file, so no sound files are needed.
fn tone(from: f32, to: f32, secs: f32) -> Vec<u8> {
    let rate = 22050u32;
    let n = (rate as f32 * secs) as u32;
    let mut w = b"RIFF".to_vec();
    w.extend((36 + n * 2).to_le_bytes());
    w.extend(b"WAVEfmt ");
    for v in [16u32, 0x0001_0001, rate, rate * 2, 0x0010_0002] { w.extend(v.to_le_bytes()); }
    w.extend(b"data");
    w.extend((n * 2).to_le_bytes());
    let mut phase = 0.0_f32;
    for i in 0..n {
        let t = i as f32 / n as f32;
        phase += (from + (to - from) * t) / rate as f32;
        let v = (phase * std::f32::consts::TAU).sin() * (1.0 - t) * 9000.0;
        w.extend((v as i16).to_le_bytes());
    }
    w
}

fn burst(g: &mut Game, at: Vec2, c: Color) {
    for i in 0..14 {
        let a = i as f32 * std::f32::consts::TAU / 14.0;
        g.parts.push((at, vec2(a.cos(), a.sin()) * (3.0 + (i % 3) as f32), 0.5, c));
    }
}

/// Sky gradient and two layers of hills that scroll slower than the level.
fn background(theme: i32, scroll: f32, sw: f32, sh: f32) {
    let (top, low, hill) = match theme {
        1 => (Color::new(0.35, 0.65, 0.95, 1.0), Color::new(0.75, 0.9, 1.0, 1.0), Color::new(0.3, 0.65, 0.35, 1.0)),
        2 => (Color::new(0.12, 0.02, 0.04, 1.0), Color::new(0.75, 0.25, 0.05, 1.0), Color::new(0.22, 0.05, 0.05, 1.0)),
        _ => (Color::new(0.02, 0.03, 0.1, 1.0), Color::new(0.16, 0.12, 0.32, 1.0), Color::new(0.08, 0.09, 0.2, 1.0)),
    };
    for i in 0..24 {
        let t = i as f32 / 23.0;
        let c = Color::new(top.r + (low.r - top.r) * t, top.g + (low.g - top.g) * t, top.b + (low.b - top.b) * t, 1.0);
        draw_rectangle(0.0, sh * i as f32 / 24.0, sw, sh / 24.0 + 1.0, c);
    }
    for (speed, radius, base, alpha) in [(6.0, 0.42, 1.12, 0.6), (14.0, 0.3, 1.1, 1.0)] {
        let step = sh * radius * 1.5;
        let shift = (scroll * speed).rem_euclid(step);
        for i in 0..(sw / step) as i32 + 3 {
            draw_circle(i as f32 * step - shift, sh * base, sh * radius, Color::new(hill.r, hill.g, hill.b, alpha));
        }
    }
}

fn color(k: Kind) -> Color {
    match k { Kind::Block => GRAY, Kind::Player => GOLD, Kind::Coin => YELLOW, Kind::Enemy => RED, Kind::Goal => GREEN, Kind::Spike => LIGHTGRAY, Kind::Spring => ORANGE, Kind::Key => SKYBLUE, Kind::Door => BROWN, Kind::Check => PURPLE }
}

fn draw_cell(k: Kind, x: f32, y: f32, z: f32) {
    let c = color(k);
    let dot = |a: f32, b: f32, r: f32, c: Color| draw_circle(x + z * a, y + z * b, z * r, c);
    let bar = |a: f32, b: f32, w: f32, h: f32, c: Color| draw_rectangle(x + z * a, y + z * b, z * w, z * h, c);
    match k {
        Kind::Coin => { dot(0.5, 0.5, 0.32, c); dot(0.5, 0.5, 0.18, GOLD); }
        Kind::Player | Kind::Enemy => {
            round(Rect::new(x, y, z, z), c);
            for a in [0.32, 0.68] { dot(a, 0.38, 0.13, WHITE); dot(a, 0.4, 0.06, BLACK); }
            bar(0.3, 0.68, 0.4, 0.08, BLACK);
        }
        Kind::Spike => {
            for i in 0..2 {
                let a = x + z * 0.5 * i as f32;
                draw_triangle(vec2(a, y + z), vec2(a + z * 0.25, y + z * 0.35), vec2(a + z * 0.5, y + z), c);
            }
        }
        Kind::Spring => { bar(0.1, 0.5, 0.8, 0.14, c); bar(0.3, 0.64, 0.4, 0.22, GRAY); bar(0.1, 0.86, 0.8, 0.14, c); }
        Kind::Key => { dot(0.3, 0.5, 0.2, c); dot(0.3, 0.5, 0.08, BLACK); bar(0.45, 0.45, 0.45, 0.1, c); bar(0.75, 0.55, 0.1, 0.18, c); }
        Kind::Door => { bar(0.05, 0.0, 0.9, 1.0, c); dot(0.75, 0.55, 0.08, GOLD); }
        Kind::Check => { bar(0.2, 0.05, 0.08, 0.95, WHITE); bar(0.28, 0.1, 0.55, 0.35, c); }
        _ => { bar(0.0, 0.0, 1.0, 1.0, c); if k == Kind::Block { bar(0.0, 0.0, 1.0, 0.18, LIGHTGRAY); } }
    }
}

fn window_conf() -> Conf {
    Conf { window_title: "Aetherion Engine".to_owned(), window_width: 1440, window_height: 720, ..Default::default() }
}

#[macroquad::main(window_conf)]
async fn main() {
    if let Ok(font) = load_ttf_font_from_bytes(include_bytes!("../assets/font.ttf")) {
        FONT.with(|f| { let _ = f.set(font); });
    }
    let mut undo: Option<Level> = None;
    let mut pinch: Option<(Vec2, f32)> = None;
    let mut gesture = false;
    migrate();
    // jump, coin, hit, win, spring
    let mut sounds = Vec::new();
    for (a, b, t) in [(320.0, 640.0, 0.12), (988.0, 1480.0, 0.09), (220.0, 60.0, 0.3), (520.0, 1560.0, 0.5), (200.0, 900.0, 0.2)] {
        sounds.push(load_sound_from_bytes(&tone(a, b, t)).await.ok());
    }
    let play = |i: usize| if let Some(s) = &sounds[i] { play_sound_once(s) };
    let logo = Texture2D::from_file_with_format(include_bytes!("../res/mipmap-xxxhdpi/ic_launcher.png"), None);
    let draw_logo = |x: f32, y: f32, s: f32| draw_texture_ex(&logo, x, y, WHITE, DrawTextureParams { dest_size: Some(vec2(s, s)), ..Default::default() });
    let mut previews: std::collections::HashMap<String, Level> = Default::default();
    let mut first = 0;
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
    let mut scripting = false;
    let (mut add_menu, mut show_left, mut show_right) = (false, true, true);
    let mut renaming: Option<String> = None;
    let mut blocked = false;
    let mut code_mode = false;
    let (mut code, mut code_error) = (String::new(), String::new());
    let (mut history, mut redo): (Vec<Level>, Vec<Level>) = (Vec::new(), Vec::new());
    let mut current = Level::default();
    let mut history_of = String::new();

    loop {
        let (sw, sh) = (screen_width(), screen_height());
        let u = sh / 14.0;
        let mouse: Vec2 = mouse_position().into();
        clear_background(Color::new(0.035, 0.045, 0.085, 1.0));

        if get_time() < 1.8 {
            draw_logo(sw / 2.0 - u * 1.5, sh / 2.0 - u * 4.5, u * 3.0);
            label("AETHERION ENGINE", sw / 2.0 - u * 4.6, sh / 2.0, u * 1.2, GOLD);
            label("SkyMC Studio", sw / 2.0 - u * 1.8, sh / 2.0 + u * 1.5, u * 0.8, SKYBLUE);
            next_frame().await;
            continue;
        }

        if page == Page::Projects {
            for i in 0..14 {
                let t = i as f32 / 14.0;
                draw_rectangle(0.0, sh * t, sw, sh / 14.0 + 1.0, Color::new(0.03 + 0.05 * t, 0.04 + 0.02 * t, 0.09 + 0.09 * t, 1.0));
            }
            draw_rectangle(0.0, 0.0, sw, u * 2.4, PANEL);
            draw_rectangle(0.0, u * 2.4, sw, 3.0, GOLD);
            draw_logo(u * 0.4, u * 0.2, u * 2.0);
            label("AETHERION ENGINE", u * 2.8, u * 1.25, u, GOLD);
            label("SkyMC Studio  |  Your projects", u * 2.8, u * 2.05, u * 0.6, GRAY);
            if button(sw - u * 5.5, u * 0.4, u * 5.0, u * 1.6, "+ NEW GAME", true) {
                name.clear();
                page = Page::NewProject;
            }
            let (cw, ch) = (sw / 4.0, u * 4.4);
            for (i, p) in list.iter().enumerate().skip(first).take(8) {
                let n = i - first;
                let r = Rect::new((n % 4) as f32 * cw + 8.0, u * 2.7 + (n / 4) as f32 * ch, cw - 16.0, ch - 12.0);
                round(r, if picked == Some(i) { ACCENT } else { BTN });
                let l = previews.entry(p.clone()).or_insert_with(|| Level::from_text(&std::fs::read_to_string(file(p)).unwrap_or_default()));
                let s = (r.w - 16.0) / 24.0;
                let sky = Rect::new(r.x + 8.0, r.y + 8.0, r.w - 16.0, r.h - u * 1.3);
                draw_rectangle(sky.x, sky.y, sky.w, sky.h, PANEL);
                for (&(x, y), &k) in &l.cells {
                    let at = vec2(sky.x + x as f32 * s, sky.y + sky.h - (18 - y) as f32 * s);
                    if x >= 0 && x < 24 && at.y >= sky.y && at.y + s <= sky.bottom() { draw_rectangle(at.x, at.y, s, s, color(k)); }
                }
                label(p, r.x + 12.0, r.bottom() - u * 0.35, u * 0.7, WHITE);
                if is_mouse_button_pressed(MouseButton::Left) && r.contains(mouse) { picked = Some(i); confirm = false; }
            }
            if list.is_empty() { label("No games yet. Tap + NEW GAME", u, u * 5.0, u * 0.8, GRAY); }
            let y = sh - u * 1.8;
            if list.len() > 8 && button(sw - u * 4.0, y, u * 3.6, u * 1.6, "MORE >", false) {
                first = if first + 8 < list.len() { first + 8 } else { 0 };
            }
            if let Some(p) = picked.and_then(|i| list.get(i)).cloned() {
                if button(u * 0.3, y, u * 4.0, u * 1.6, "OPEN", true) {
                    if let Ok(t) = std::fs::read_to_string(file(&p)) {
                        level = Level::from_text(&t);
                        name = p.clone();
                        selected = None;
                        cam = vec2(0.0, 5.0);
                        status = "";
                        page = Page::Editor;
                        previews.clear();
                    }
                }
                if button(u * 4.5, y, u * 4.0, u * 1.6, "DUPLICATE", false) {
                    let copy = format!("{p} COPY");
                    if !list.contains(&copy) && std::fs::copy(file(&p), file(&copy)).is_ok() {
                        list = projects();
                        picked = None;
                    }
                }
                if button(u * 8.7, y, u * 4.0, u * 1.6, if confirm { "SURE?" } else { "DELETE" }, false) {
                    if confirm {
                        let _ = std::fs::remove_file(file(&p));
                        previews.clear();
                        list = projects();
                        picked = None;
                        first = 0;
                    }
                    confirm = !confirm;
                }
            }
        } else if page == Page::NewProject {
            label(if renaming.is_some() { "New name:" } else { "Project name:" }, u, u * 1.5, u, WHITE);
            while let Some(c) = get_char_pressed() {
                if (c.is_ascii_alphanumeric() || c == ' ') && name.len() < 18 { name.push(c.to_ascii_uppercase()); }
            }
            if button(sw - u * 7.0, u * 0.6, u * 6.6, u * 1.5, "PHONE KEYBOARD", false) {
                macroquad::miniquad::window::show_keyboard(true);
            }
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
            if button(0.0, y, w * 2.5, u * 1.8, "CANCEL", false) {
                macroquad::miniquad::window::show_keyboard(false);
                page = match renaming.take() { Some(old) => { name = old; Page::Editor } None => Page::Projects };
            }
            if button(w * 2.5, y, w * 3.5, u * 1.8, "SPACE", false) && !name.is_empty() { name.push(' '); }
            if button(w * 6.0, y, w * 1.5, u * 1.8, "DEL", false) { name.pop(); }
            let free = !name.trim().is_empty() && !list.iter().any(|p| p == name.trim());
            if button(w * 7.5, y, w * 2.5, u * 1.8, "CREATE", free) && free {
                name = name.trim().to_string();
                macroquad::miniquad::window::show_keyboard(false);
                if let Some(old) = renaming.take() {
                    if std::fs::rename(file(&old), file(&name)).is_ok() {
                        status = "Renamed";
                    } else {
                        name = old;
                        status = "Rename failed";
                    }
                } else {
                    level = Level::default();
                    save(&name, &level);
                    selected = None;
                    cam = vec2(0.0, 5.0);
                    status = "Created";
                }
                list = projects();
                picked = None;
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
            if is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) { dir = -1.0; }
            if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) { dir = 1.0; }
            if is_key_down(KeyCode::Space) || is_key_down(KeyCode::Up) { jump = true; }
            let pl = &mut g.scene.entities[0];
            pl.vx = dir * g.speed as f32;
            let jumped = jump && pl.vy == 0.0;
            if jumped { pl.vy = -(g.jump as f32); }
            if jumped { fire(g, &level, 2, 1); play(0); }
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
            fire(g, &level, 1, taken);
            if taken > 0 { play(1); burst(g, vec2(p.x + 0.5, p.y + 0.5), YELLOW); }
            if level.stomp == 1 && p.vy > 0.0 {
                let found = (0..g.dirs.len()).find(|&i| {
                    let e = &g.scene.entities[i + 1];
                    p.overlaps(e) && p.y < e.y - 0.3
                });
                if let Some(i) = found {
                    g.dirs.remove(i);
                    g.scene.entities.remove(i + 1);
                    g.scene.entities[0].vy = -10.0;
                    fire(g, &level, 3, 1);
                    play(2);
                    burst(g, vec2(p.x + 0.5, p.y + 1.0), RED);
                }
            }
            g.time += get_frame_time();
            let had = g.keys.len();
            g.keys.retain(|c| !touching(*c));
            if had > 0 && g.keys.is_empty() { g.scene.entities.retain(|e| e.name != "door"); }
            if p.vy >= 0.0 && level.cells_of(Kind::Spring).any(touching) { g.scene.entities[0].vy = -22.0; play(4); }
            if let Some(c) = level.cells_of(Kind::Check).find(|c| touching(*c)) { g.respawn = Some(c); }
            let spiked = level.cells_of(Kind::Spike).any(touching);
            let hit = spiked || g.scene.entities[1..=g.dirs.len()].iter().any(|e| p.overlaps(e));
            let won = g.win || (g.coins.is_empty() && level.cells_of(Kind::Goal).any(touching));

            let target = vec2((p.x - sw / z / 2.0).max(0.0), p.y - 9.0);
            let off = g.cam.unwrap_or(target).lerp(target, (get_frame_time() * 8.0).min(1.0));
            g.cam = Some(off);
            background(level.theme, off.x, sw, sh);
            let at = |x: f32, y: f32| ((x - off.x) * z, (y - off.y) * z);
            for (x, y) in level.cells_of(Kind::Goal) {
                let (a, b) = at(x as f32, y as f32);
                draw_cell(Kind::Goal, a, b, z);
            }
            for (&(x, y), &k) in &level.cells {
                if matches!(k, Kind::Spike | Kind::Spring | Kind::Check) || (k == Kind::Key && g.keys.contains(&(x, y))) {
                    let (a, b) = at(x as f32, y as f32);
                    draw_cell(k, a, b, z);
                }
            }
            for &(x, y) in &g.coins {
                let (a, b) = at(x as f32, y as f32);
                draw_cell(Kind::Coin, a, b, z);
            }
            for e in &g.scene.entities {
                let k = match e.name.as_str() { "door" => Kind::Door, "player" => Kind::Player, "enemy" => Kind::Enemy, _ => Kind::Block };
                let (a, b) = at(e.x, e.y);
                draw_cell(k, a, b, z);
            }
            let dt = get_frame_time();
            for part in &mut g.parts {
                part.0 += part.1 * dt;
                part.2 -= dt;
                let (a, b) = at(part.0.x, part.0.y);
                draw_circle(a, b, z * 0.22 * part.2.max(0.0), part.3);
            }
            g.parts.retain(|part| part.2 > 0.0);
            for (x, s) in [(0.02, "<"), (0.22, ">"), (0.8, "JUMP")] {
                draw_rectangle(sw * x, sh - u * 3.0, sw * 0.16, u * 2.5, Color::new(1.0, 1.0, 1.0, 0.12));
                label(s, sw * x + u, sh - u * 1.5, u, WHITE);
            }
            if level.ui & 1 != 0 { label(&format!("Coins left: {}", g.coins.len()), u, u, u * 0.8, SKYBLUE); }
            if level.ui & 2 != 0 { label(&format!("Time {}", g.time as i32), u, u * 2.0, u * 0.8, WHITE); }
            if level.ui & 4 != 0 { label(&name, sw / 2.0 - u * 2.0, u, u * 0.9, GOLD); }
            let stop = button(sw - u * 4.0, 0.0, u * 4.0, u * 1.5, "STOP", true);
            if won { status = "YOU WIN!"; play(3); } else if hit || p.y > 40.0 {
                play(2);
                if let Some((x, y)) = g.respawn {
                    let pl = &mut g.scene.entities[0];
                    (pl.x, pl.y, pl.vy) = (x as f32, y as f32, 0.0);
                } else {
                    *g = Game::new(&level);
                }
                let pl = &g.scene.entities[0];
                let back = vec2(pl.x + 0.5, pl.y + 0.5);
                burst(g, back, SKYBLUE);
            }
            if stop || won { game = None; }
        } else {
            // Remember each finished change, for undo and redo
            if history_of != name {
                history_of = name.clone();
                current = level.clone();
                history.clear();
                redo.clear();
            } else if level != current && !is_mouse_button_down(MouseButton::Left) {
                history.push(std::mem::replace(&mut current, level.clone()));
                if history.len() > 50 { history.remove(0); }
                redo.clear();
            }
            let (left, right, top, bottom) = (if show_left { sw * 0.17 } else { 0.0 }, if show_right { sw * 0.79 } else { sw }, u * 1.5, sh - u * 1.7);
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
            // A touch that began on a menu must not paint after the menu closes
            if !is_mouse_button_down(MouseButton::Left) {
                blocked = false;
            } else if scripting || add_menu {
                blocked = true;
            }
            if !blocked && !gesture && view.contains(mouse) && !on_zoom && is_mouse_button_down(MouseButton::Left) {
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
            if !scripting && button(right - u * 3.2, top, u * 1.6, u * 1.4, "-", false) { zoom = (zoom - 0.2).max(0.4); }
            if !scripting && button(right - u * 1.6, top, u * 1.6, u * 1.4, "+", false) { zoom = (zoom + 0.2).min(2.0); }

            draw_logo(u * 0.15, u * 0.15, u * 1.2);
            if button(u * 1.5, 0.0, u * 2.4, top, "< BACK", false) {
                save(&name, &level);
                list = projects();
                page = Page::Projects;
            }
            for (i, t) in ["SELECT", "PAINT", "ERASE", "HAND"].iter().enumerate() {
                if tool_button(u * (4.2 + i as f32 * 1.75), u * 1.75, top, i, t, tool == i) { tool = i; }
            }
            if tool_button(u * 11.5, u * 1.75, top, 4, "UNDO", false) {
                if let Some(old) = history.pop() {
                    redo.push(std::mem::replace(&mut current, old.clone()));
                    level = old;
                    status = "Undone";
                }
            }
            if tool_button(u * 13.25, u * 1.75, top, 5, "REDO", false) {
                if let Some(next) = redo.pop() {
                    history.push(std::mem::replace(&mut current, next.clone()));
                    level = next;
                    status = "Redone";
                }
            }
            label(status, left + 10.0, bottom - 10.0, u * 0.55, GRAY);
            if button(u * 15.4, 0.0, u * 7.0, top, &format!("{name}  (rename)"), false) {
                save(&name, &level);
                renaming = Some(name.clone());
                name.clear();
                page = Page::NewProject;
            }
            if tool_button(sw - u * 4.4, u * 2.1, top, 6, "SAVE", false) {
                status = if save(&name, &level) { "Saved" } else { "Save failed" };
            }
            if tool_button(sw - u * 2.2, u * 2.2, top, 7, "PLAY", true) { game = Some(Game::new(&level)); }

            if show_left {
            label("SCENE", u * 0.3, top + u * 0.8, u * 0.7, SKYBLUE);
            let items: Vec<_> = level.cells.iter().filter(|(_, k)| **k != Kind::Block).map(|(c, k)| (*c, *k)).collect();
            for (i, (c, k)) in items.iter().enumerate().take(9) {
                if button(0.0, top + u * (1.2 + i as f32), left - 3.0, u, k.name(), selected == Some(*c)) {
                    selected = Some(*c);
                    cam = vec2(c.0 as f32, c.1 as f32) - vec2(view.w, view.h) / z / 2.0;
                }
            }

            }
            if show_right {
            let (x, w) = (right + 3.0, sw - right - 3.0);
            let row = |i: f32| top + u * (1.1 + i * 1.08);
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
                if k != Kind::Player && button(x, row(2.2), w, u * 1.0, "DELETE", false) {
                    level.cells.remove(&(cx, cy));
                }
                if button(x, row(3.4), w, u * 1.0, "DONE", false) { selected = None; }
            } else {
                if button(x, row(0.0), w, u * 1.0, &format!("SPEED {}", level.speed), false) {
                    level.speed = if level.speed >= 9 { 3 } else { level.speed + 1 };
                }
                if button(x, row(1.0), w, u * 1.0, &format!("JUMP {}", level.jump), false) {
                    level.jump = if level.jump >= 19 { 11 } else { level.jump + 2 };
                }
                let title = format!("SCRIPTS ({})", level.rules.len());
                if button(x, row(2.0), w, u * 1.0, &title, scripting) { scripting = !scripting; }
                let theme = ["THEME: NIGHT", "THEME: DAY", "THEME: LAVA"][level.theme.clamp(0, 2) as usize];
                if button(x, row(7.5), w, u * 1.0, theme, false) { level.theme = (level.theme + 1) % 3; status = "Not saved"; }
                label("GAME UI", x + u * 0.3, row(4.0) + u * 0.8, u * 0.6, SKYBLUE);
                for (i, (bit, text)) in [(1, "COINS"), (2, "TIMER"), (4, "TITLE")].iter().enumerate() {
                    if button(x, row(4.8 + i as f32 * 0.9), w, u * 0.95, text, level.ui & bit != 0) { level.ui ^= bit; status = "Not saved"; }
                }
                if button(x, row(3.0), w, u * 1.0, "STOMP", level.stomp == 1) { level.stomp = 1 - level.stomp; }
            }

            }
            if scripting {
                draw_rectangle(view.x, view.y, view.w, view.h, PANEL);
                let half = u * 3.4;
                if button(view.x + u * 0.3, view.y + 4.0, half, u * 1.1, "NODES", !code_mode) {
                    code_mode = false;
                    macroquad::miniquad::window::show_keyboard(false);
                }
                if button(view.x + u * 0.3 + half, view.y + 4.0, half, u * 1.1, "CODE", code_mode) {
                    code_mode = true;
                    code = to_code(&level.rules);
                    code_error.clear();
                    while get_char_pressed().is_some() {}
                }
                if button(view.right() - u * 3.4, view.y + 4.0, u * 3.2, u * 1.1, "CLOSE", false) {
                    scripting = false;
                    macroquad::miniquad::window::show_keyboard(false);
                }

                if code_mode {
                    let old = code.clone();
                    while let Some(c) = get_char_pressed() {
                        let c = c.to_ascii_lowercase();
                        if c.is_ascii_alphanumeric() || " _:".contains(c) { code.push(c); }
                    }
                    if is_key_pressed(KeyCode::Enter) { code.push('\n'); }
                    if is_key_pressed(KeyCode::Backspace) { code.pop(); }

                    for (n, line) in code.split('\n').enumerate().take(7) {
                        let y = view.y + u * (2.0 + n as f32 * 0.65);
                        label(&format!("{}", n + 1), view.x + u * 0.4, y, u * 0.6, GRAY);
                        label(line, view.x + u * 1.3, y, u * 0.65, WHITE);
                    }
                    let ok = code_error.is_empty();
                    label(if ok { "No errors" } else { &code_error }, view.x + u * 0.4, view.bottom() - u * 3.8, u * 0.6, if ok { GREEN } else { RED });

                    let w = view.w / 6.0;
                    let words = ["on"].iter().chain(EVENT_WORDS.iter()).chain(ACTION_WORDS.iter());
                    for (n, word) in words.enumerate() {
                        let y = view.bottom() - u * 3.4 + (n / 6) as f32 * u * 1.1;
                        if button(view.x + (n % 6) as f32 * w, y, w, u * 1.1, word, false) {
                            if !code.is_empty() && !code.ends_with([' ', '\n']) { code.push(' '); }
                            code.push_str(word);
                            code.push(' ');
                        }
                    }
                    let y = view.bottom() - u * 1.2;
                    if button(view.x + w * 5.0, y - u * 1.1, w, u * 1.1, "NEW LINE", false) { code.push('\n'); }
                    if button(view.x, y, w * 2.0, u * 1.1, "DEL WORD", false) {
                        let keep = code.trim_end().rfind([' ', '\n']).map_or(0, |p| p + 1);
                        code.truncate(keep);
                    }
                    if button(view.x + w * 2.0, y, w * 2.0, u * 1.1, "KEYBOARD", false) {
                        macroquad::miniquad::window::show_keyboard(true);
                    }
                    if code != old {
                        match parse_code(&code) {
                            Ok(rules) => {
                                level.rules = rules;
                                code_error.clear();
                                status = "Not saved";
                            }
                            Err(e) => code_error = e,
                        }
                    }
                } else {
                    let mut removed = None;
                    for (i, rule) in level.rules.iter_mut().enumerate() {
                        let y = view.y + u * (1.6 + i as f32 * 1.3);
                        let (ax, bx, bw) = (view.x + u * 0.3, view.x + view.w * 0.5, view.w * 0.32);
                        let when = format!("WHEN {}", EVENTS[rule.0.clamp(0, 3) as usize]);
                        let act = format!("DO {}", ACTIONS[rule.1.clamp(0, 5) as usize]);
                        draw_line(ax + bw, y + u * 0.6, bx, y + u * 0.6, 4.0, GOLD);
                        if button(ax, y, bw, u * 1.2, &when, true) { rule.0 = (rule.0 + 1) % 4; status = "Not saved"; }
                        if button(bx, y, bw, u * 1.2, &act, false) { rule.1 = (rule.1 + 1) % 6; status = "Not saved"; }
                        draw_circle(ax + bw, y + u * 0.6, u * 0.18, GOLD);
                        draw_circle(bx, y + u * 0.6, u * 0.18, SKYBLUE);
                        if button(view.right() - u * 1.6, y, u * 1.4, u * 1.2, "X", false) { removed = Some(i); }
                    }
                    if let Some(i) = removed { level.rules.remove(i); }
                    if level.rules.len() < 6 && button(view.x + u * 0.3, view.bottom() - u * 1.5, view.w * 0.5, u * 1.3, "+ ADD NODE", false) {
                        level.rules.push((1, 0));
                        status = "Not saved";
                    }
                }
            }

            if add_menu {
                let r = Rect::new(view.x + u * 0.4, view.bottom() - u * 6.2, u * 15.0, u * 6.0);
                round(r, GOLD);
                round(Rect::new(r.x + 2.0, r.y + 2.0, r.w - 4.0, r.h - 4.0), PANEL);
                label("ADD OBJECT", r.x + u * 0.4, r.y + u * 0.8, u * 0.65, GOLD);
                for (i, k) in Kind::ALL.iter().enumerate() {
                    let b = Rect::new(r.x + 8.0 + (i % 5) as f32 * u * 2.95, r.y + u * 1.1 + (i / 5) as f32 * u * 2.4, u * 2.85, u * 2.3);
                    if button(b.x, b.y, b.w, b.h, "", kind == *k) {
                        kind = *k;
                        tool = 1;
                        add_menu = false;
                    }
                    draw_cell(*k, b.x + b.w / 2.0 - u * 0.5, b.y + u * 0.3, u);
                    label(k.name(), b.x + u * 0.4, b.bottom() - u * 0.25, u * 0.55, WHITE);
                }
            }

            let (dy, dh) = (bottom + 4.0, sh - bottom - 6.0);
            if button(u * 0.2, dy, u * 4.2, dh, "+ ADD", add_menu) {
                add_menu = !add_menu;
                scripting = false;
            }
            draw_cell(kind, u * 4.7, dy + dh / 2.0 - u * 0.45, u * 0.9);
            label(kind.name(), u * 5.9, dy + dh / 2.0 + u * 0.2, u * 0.65, WHITE);
            if button(u * 9.0, dy, u * 5.0, dh, "SCRIPTS", scripting) {
                scripting = !scripting;
                add_menu = false;
            }
            if button(sw - u * 9.4, dy, u * 4.6, dh, "SCENE", show_left) { show_left = !show_left; }
            if button(sw - u * 4.7, dy, u * 4.6, dh, "INSPECTOR", show_right) { show_right = !show_right; }
        }
        if page != Page::Editor { history_of.clear(); }
        next_frame().await
    }
}
