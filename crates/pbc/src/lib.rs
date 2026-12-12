//! lecture et validation du format .pbc (Annexe A)
#![forbid(unsafe_code)]

pub mod decode;
pub mod error;
pub mod instructions;
pub mod program;
mod reader;

pub use decode::{DecodeError, decode_at};
pub use error::LoadError;
pub use instructions::Instruction;
pub use program::Program;
