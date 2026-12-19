#![targets("x86_64-linux")]
pub use rsqrt_core::*;
mod bench;
fn main() { bench::run(); }
