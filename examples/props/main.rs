//! Makes everything the places are dressed in, in simple shapes and flat colors, and
//! writes it as `assets/props.mesh`: `cargo run -q --release --example props`. What stands
//! where, and how large, is `src/dress`'s, which this asks: a model is made once for each
//! kind, paint and size that some place has.

mod models;

fn main() {
    let (text, count, triangles) = models::written();
    println!("{count} models, {triangles} triangles, {} KB", text.len() / 1024);
    std::fs::write("assets/props.mesh", text).expect("the file is written");
}
