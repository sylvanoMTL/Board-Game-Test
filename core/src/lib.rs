//! Magouilles et Châtiments: rules, bots and rooms. No network, no clock, no files,
//! so the same code runs in the server and in the browser (WebAssembly).
#![recursion_limit = "512"] // for the long json! in game.rs
pub mod bot;
pub mod game;
pub mod hub;
pub mod rng;
