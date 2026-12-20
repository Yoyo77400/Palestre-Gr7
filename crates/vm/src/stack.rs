//! La pile de données d'un tour (B.1)

use crate::fault::Fault;

/// Nombre d'emplacements de la pile de données (B.1).
pub const DATA_STACK_CAPACITY: usize = 64;

/// Une pile d'au plus 64 valeurs `i64`.
///
/// Le tableau a sa taille définitive dès la création : empiler n'alloue
/// jamais, et dépasser la borne rend une faute au lieu de paniquer.
#[derive(Debug)]
pub struct DataStack {
    slots: [i64; DATA_STACK_CAPACITY],
    len: usize,
}

impl DataStack {
    /// Une pile vide.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            slots: [0; DATA_STACK_CAPACITY],
            len: 0,
        }
    }

    /// Pose `value` au sommet.
    ///
    /// # Errors
    ///
    /// Rend [`Fault::StackOverflow`] si la pile contient déjà 64 valeurs.
    pub fn push(&mut self, value: i64) -> Result<(), Fault> {
        // `.get_mut(len)` rend `None` quand `len` vaut 64 : la pile est pleine.
        match self.slots.get_mut(self.len) {
            Some(slot) => {
                *slot = value;
                // `len` vaut au plus 63 ici : l'addition ne peut pas déborder.
                self.len = self.len.wrapping_add(1);
                Ok(())
            }
            None => Err(Fault::StackOverflow),
        }
    }

    /// Retire la valeur du sommet et la rend.
    ///
    /// # Errors
    ///
    /// Rend [`Fault::StackUnderflow`] si la pile est vide.
    pub fn pop(&mut self) -> Result<i64, Fault> {
        // Les `len` premières cases sont la partie occupée. Le motif exige au
        // moins une valeur : une pile vide tombe dans `_`.
        match self.slots.get(..self.len) {
            Some([rest @ .., top]) => {
                let value = *top;
                self.len = rest.len();
                Ok(value)
            }
            _ => Err(Fault::StackUnderflow),
        }
    }

    /// Vide la pile, comme au début de chaque tour (B.1).
    pub fn clear(&mut self) {
        self.len = 0;
    }
}

impl Default for DataStack {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::{DATA_STACK_CAPACITY, DataStack};
    use crate::fault::Fault;

    #[test]
    fn pop_returns_the_last_value_pushed() {
        let mut stack = DataStack::new();
        stack.push(1).unwrap();
        stack.push(-2).unwrap();
        assert_eq!(stack.pop(), Ok(-2));
        assert_eq!(stack.pop(), Ok(1));
    }

    #[test]
    fn pop_on_an_empty_stack_underflows() {
        let mut stack = DataStack::new();
        assert_eq!(stack.pop(), Err(Fault::StackUnderflow));
        stack.push(7).unwrap();
        stack.pop().unwrap();
        assert_eq!(stack.pop(), Err(Fault::StackUnderflow));
    }

    #[test]
    fn the_sixty_fifth_push_overflows_and_changes_nothing() {
        let mut stack = DataStack::new();
        for value in 0..DATA_STACK_CAPACITY {
            stack.push(value as i64).unwrap();
        }
        assert_eq!(stack.push(99), Err(Fault::StackOverflow));
        assert_eq!(stack.pop(), Ok(63));
    }

    #[test]
    fn clear_empties_the_stack() {
        let mut stack = DataStack::new();
        stack.push(5).unwrap();
        stack.clear();
        assert_eq!(stack.pop(), Err(Fault::StackUnderflow));
    }
}
