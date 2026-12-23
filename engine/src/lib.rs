//! Draws 3D films by following light through scenes that are written as code. No GPU, no libraries but Rust's own.
//!
//! A film is a crate of its own (see films/hello): it makes its shapes once (`Kit`), names its shots, and each shot
//! is a function of time that gives a `Scene`. `film::run!` turns that into a program with `still`, `sheet`, `check` and `render`.
pub mod beats;
pub mod bvh;
pub mod film;
pub mod font;
pub mod kit;
pub mod maps;
pub mod math;
pub mod motion;
pub mod post;
pub mod rt;
pub mod settle;

/// Everything a film needs: `use film::prelude::*;`
pub mod prelude {
    pub use crate::film::Shot;
    pub use crate::font::{arc, circle, hole, plate, P2};
    pub use crate::kit::*;
    pub use crate::maps::{ROOF, ROUND, SOFT, WARM};
    pub use crate::math::*;
    pub use crate::motion::*;
    pub use crate::rt::{mat, Cam, Mat, Scene};
    pub use std::f32::consts::{PI, TAU};
}

/// The whole of a film's `main`: what makes its shapes, and its shots in order.
#[macro_export]
macro_rules! run {
    ($kit:expr, $shots:expr) => {
        $crate::film::run(env!("CARGO_MANIFEST_DIR"), $kit, $shots)
    };
}
