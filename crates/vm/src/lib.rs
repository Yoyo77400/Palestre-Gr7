//! exécution d'un tour de bytecode (Annexes B et D)
#![forbid(unsafe_code)]

pub mod fault;
pub mod gas;
pub mod stack;

pub use fault::Fault;
pub use stack::Stack;
