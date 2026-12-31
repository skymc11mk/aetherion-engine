use aetherion_engine::{Entity, Scene};

fn main() {
    let mut scene = Scene { gravity: 10.0, ..Default::default() };
    scene.entities.push(Entity::new("player", 0.0, 0.0, 1.0, 1.0, false));
    scene.entities.push(Entity::new("ground", -5.0, 5.0, 10.0, 1.0, true));

    println!("Powered by Aetherion Engine | SkyMC Studio");
    for frame in 0..=90 {
        if frame % 15 == 0 {
            let p = &scene.entities[0];
            println!("frame {:>2}: {} y = {:.2}", frame, p.name, p.y);
        }
        scene.step(1.0 / 60.0);
    }
}
