//! exécution d'un tour de bytecode (Annexes B et D)
#![forbid(unsafe_code)]

pub mod call_stack;
pub mod environment;
pub mod fault;
pub mod gas;
pub mod machine;
pub mod memory;
pub mod stack;
pub mod trace;

pub use call_stack::CallStack;
pub use environment::{Action, Attempt, Environment, Unavailable};
pub use fault::Fault;
pub use machine::{Machine, Outcome};
pub use memory::Memory;
pub use stack::DataStack;
pub use trace::Trace;
