//! La pile d'appels d'un tour (B.1)

use crate::fault::Fault;

/// Nombre d'adresses de retour que la pile d'appels peut contenir (B.1).
pub const CALL_STACK_CAPACITY: usize = 16;

/// Une pile d'au plus 16 adresses de retour.
///
/// Elle est écrite comme [`crate::DataStack`] : un tableau de taille fixe et
/// une longueur (D-008). Seuls changent le type rangé et les deux fautes.
#[derive(Debug)]
pub struct CallStack {
    slots: [usize; CALL_STACK_CAPACITY],
    len: usize,
}

impl CallStack {
    /// Une pile d'appels vide.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            slots: [0; CALL_STACK_CAPACITY],
            len: 0,
        }
    }

    /// Retient `return_address`, l'adresse où reprendre après l'appel.
    ///
    /// # Errors
    ///
    /// Rend [`Fault::CallStackOverflow`] si 16 appels sont déjà en cours.
    pub fn push(&mut self, return_address: usize) -> Result<(), Fault> {
        match self.slots.get_mut(self.len) {
            Some(slot) => {
                *slot = return_address;
                // `len` vaut au plus 15 ici : l'addition ne peut pas déborder.
                self.len = self.len.wrapping_add(1);
                Ok(())
            }
            None => Err(Fault::CallStackOverflow),
        }
    }

    /// Retire et rend l'adresse de retour de l'appel le plus récent.
    ///
    /// # Errors
    ///
    /// Rend [`Fault::CallStackUnderflow`] si aucun appel n'est en cours.
    pub fn pop(&mut self) -> Result<usize, Fault> {
        match self.slots.get(..self.len) {
            Some([rest @ .., top]) => {
                let return_address = *top;
                self.len = rest.len();
                Ok(return_address)
            }
            _ => Err(Fault::CallStackUnderflow),
        }
    }

    /// Vide la pile d'appels, comme au début de chaque tour (B.1).
    pub fn clear(&mut self) {
        self.len = 0;
    }
}

impl Default for CallStack {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::{CALL_STACK_CAPACITY, CallStack};
    use crate::fault::Fault;

    #[test]
    fn pop_returns_the_most_recent_return_address() {
        let mut calls = CallStack::new();
        calls.push(3).unwrap();
        calls.push(40).unwrap();
        assert_eq!(calls.pop(), Ok(40));
        assert_eq!(calls.pop(), Ok(3));
    }

    #[test]
    fn return_without_a_call_underflows() {
        let mut calls = CallStack::new();
        assert_eq!(calls.pop(), Err(Fault::CallStackUnderflow));
    }

    #[test]
    fn the_seventeenth_call_overflows_and_changes_nothing() {
        let mut calls = CallStack::new();
        for address in 0..CALL_STACK_CAPACITY {
            calls.push(address).unwrap();
        }
        assert_eq!(calls.push(99), Err(Fault::CallStackOverflow));
        assert_eq!(calls.pop(), Ok(15));
    }

    #[test]
    fn clear_forgets_every_call() {
        let mut calls = CallStack::new();
        calls.push(7).unwrap();
        calls.clear();
        assert_eq!(calls.pop(), Err(Fault::CallStackUnderflow));
    }
}
