#![forbid(unsafe_code)]

#[cfg(target_arch = "wasm32")]
mod browser;
pub mod geometry;
pub mod model;
#[cfg(not(target_arch = "wasm32"))]
pub mod site;
