//! Pile de données d'un tour (B.1)

use crate::Fault;

/// Nombre maximal de valeurs sur la pile de données (B.1).
pub const STACK_SIZE: usize = 64;

/// La pile de données : au plus 64 valeurs `i64`, vidée au début de chaque tour.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Stack {
    values: Vec<i64>,
}

impl Stack {
    /// Une pile vide.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Empile une valeur.
    ///
    /// # Errors
    ///
    /// `Fault::StackOverflow` si la pile contient déjà 64 valeurs.
    pub fn push(&mut self, value: i64) -> Result<(), Fault> {
        if self.values.len() >= STACK_SIZE {
            return Err(Fault::StackOverflow);
        }
        self.values.push(value);
        Ok(())
    }

    /// Dépile la valeur du sommet.
    ///
    /// # Errors
    ///
    /// `Fault::StackUnderflow` si la pile est vide.
    pub fn pop(&mut self) -> Result<i64, Fault> {
        self.values.pop().ok_or(Fault::StackUnderflow)
    }

    /// Nombre de valeurs sur la pile.
    #[must_use]
    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// Vrai si la pile est vide.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// Vide la pile (début de tour, E.2).
    pub fn clear(&mut self) {
        self.values.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::{STACK_SIZE, Stack};
    use crate::Fault;

    #[test]
    fn pop_returns_the_last_pushed_value() {
        let mut stack = Stack::new();
        assert_eq!(stack.push(1), Ok(()));
        assert_eq!(stack.push(2), Ok(()));
        assert_eq!(stack.pop(), Ok(2));
        assert_eq!(stack.pop(), Ok(1));
        assert!(stack.is_empty());
    }

    #[test]
    fn pop_on_an_empty_stack_is_an_underflow() {
        assert_eq!(Stack::new().pop(), Err(Fault::StackUnderflow));
    }

    #[test]
    fn the_65th_push_is_an_overflow() {
        let mut stack = Stack::new();
        for value in 0..64 {
            assert_eq!(stack.push(value), Ok(()));
        }
        assert_eq!(stack.len(), STACK_SIZE);
        assert_eq!(stack.push(64), Err(Fault::StackOverflow));
        assert_eq!(stack.len(), STACK_SIZE);
    }

    #[test]
    fn clear_empties_the_stack() {
        let mut stack = Stack::new();
        assert_eq!(stack.push(7), Ok(()));
        stack.clear();
        assert!(stack.is_empty());
    }
}
