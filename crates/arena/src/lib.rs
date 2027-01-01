//! monde de jeu (Annexe E)
#![forbid(unsafe_code)]

mod agent;
mod board;
mod game;
mod world;

pub use agent::Agent;
pub use board::{Board, Cell};
pub use game::{Player, play, play_round};
pub use world::World;
