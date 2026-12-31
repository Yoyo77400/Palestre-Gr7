//! monde de jeu (Annexe E)
#![forbid(unsafe_code)]

mod agent;
mod board;
mod world;

pub use agent::Agent;
pub use board::{Board, Cell};
pub use world::World;
