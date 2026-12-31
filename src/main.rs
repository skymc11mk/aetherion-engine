use aetherion_engine::{Entity, Scene};
use macroquad::prelude::*;

#[macroquad::main("Aetherion Engine")]
async fn main() {
    let mut scene = Scene { gravity: 30.0, ..Default::default() };
    scene.entities.push(Entity::new("player", 4.0, 0.0, 1.0, 1.0, false));
    scene.entities.push(Entity::new("ground", -5.0, 14.0, 30.0, 1.0, true));
    scene.entities.push(Entity::new("left", -1.0, -20.0, 1.0, 40.0, true));
    scene.entities.push(Entity::new("right", 10.0, -20.0, 1.0, 40.0, true));

    loop {
        let unit = screen_width() / 10.0;
        let mut dir = 0.0;
        let mut jump = is_key_down(KeyCode::Space);
        if is_key_down(KeyCode::Left) { dir = -1.0; }
        if is_key_down(KeyCode::Right) { dir = 1.0; }
        for t in touches() {
            if t.position.y < screen_height() / 2.0 {
                jump = true;
            } else if t.position.x < screen_width() / 2.0 {
                dir = -1.0;
            } else {
                dir = 1.0;
            }
        }

        let player = &mut scene.entities[0];
        player.vx = dir * 5.0;
        // vy is zero only after landing (or for an instant at the start)
        if jump && player.vy == 0.0 {
            player.vy = -15.0;
        }
        scene.step(get_frame_time().min(1.0 / 30.0));

        clear_background(Color::from_rgba(12, 12, 28, 255));
        for e in &scene.entities {
            let color = if e.is_static { GRAY } else { GOLD };
            draw_rectangle(e.x * unit, e.y * unit, e.w * unit, e.h * unit, color);
        }
        draw_text("Aetherion Engine", 30.0, 90.0, unit * 0.8, WHITE);
        draw_text("SkyMC Studio", 30.0, 90.0 + unit, unit * 0.5, SKYBLUE);
        next_frame().await
    }
}
