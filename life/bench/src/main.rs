#![targets("x86_64-linux")]
pub use life_core::*;
mod bench;
fn main() { bench::run(); }
