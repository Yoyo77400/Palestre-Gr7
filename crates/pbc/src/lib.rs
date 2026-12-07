//! lecture et validation du format .pbc (Annexe A)
#![forbid(unsafe_code)]

pub mod error;
pub mod instructions;
pub mod program;
mod reader;

pub use error::LoadError;
pub use program::Program;
