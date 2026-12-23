//! The icon: a play button of enamel on black glass. `tools/pictures.sh` draws it and the pictures of the README.
use film::prelude::*;

fn main() {
    film::run!(kit, &[("icon", 1., icon)])
}

fn kit(k: &mut Kit) {
    // a triangle with round corners, its point to the right
    let mut line = vec![];
    for corner in 0..3 {
        let a = corner as f32 * TAU / 3.;
        arc(&mut line, 0.60 * a.cos(), 0.60 * a.sin(), 0.24, a - PI / 3., a + PI / 3., 14);
    }
    k.outline("play", &[line], 0.62, 0.15);
}

fn icon(k: &Kit, _: f32) -> Scene {
    let mut s = Scene::new(camera(v(-1.35, 1.05, 4.6), v(0.10, 0.60, 0.), 31.));
    s.studio(WARM, 0.30, 1.9);
    s.lamps();
    k.put(&mut s, "play", v(0., 0.775, 0.), M3::ry(0.10), 1., enamel(colour(0xFF4A1A)));
    s.look.vig = 0.25;
    s
}
