#[cfg(all(feature = "us5-desktop-fixture", not(debug_assertions)))]
compile_error!("US5 desktop fixture must never compile as release");

pub mod core;
pub mod ipc;
pub mod security;
pub mod services;
