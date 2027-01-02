//! La mémoire d'un agent (B.1)

use crate::fault::Fault;

/// Nombre de cellules de la mémoire d'un agent (B.1).
pub const MEMORY_SIZE: usize = 256;

/// Les 256 cellules `i64` d'un agent, aux adresses `0..=255`.
///
/// La mémoire persiste d'un tour à l'autre : contrairement aux piles, la
/// machine ne la vide jamais.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Memory {
    cells: [i64; MEMORY_SIZE],
}

impl Memory {
    /// Une mémoire dont toutes les cellules valent zéro.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            cells: [0; MEMORY_SIZE],
        }
    }

    /// Une mémoire déjà remplie avec ces 256 valeurs.
    #[must_use]
    pub const fn from_cells(cells: [i64; MEMORY_SIZE]) -> Self {
        Self { cells }
    }

    /// Les 256 cellules, dans l'ordre des adresses.
    #[must_use]
    pub const fn cells(&self) -> &[i64] {
        &self.cells
    }

    /// Lit la cellule à l'adresse `addr`.
    ///
    /// # Errors
    ///
    /// Rend [`Fault::OutOfBounds`] si `addr` est hors de `0..=255`.
    pub fn load(&self, addr: i64) -> Result<i64, Fault> {
        // Une adresse négative échoue à la conversion, une adresse trop
        // grande échoue au `.get` : les deux sont hors de la mémoire.
        match usize::try_from(addr) {
            Ok(index) => match self.cells.get(index) {
                Some(cell) => Ok(*cell),
                None => Err(Fault::OutOfBounds),
            },
            Err(_) => Err(Fault::OutOfBounds),
        }
    }

    /// Écrit `value` dans la cellule à l'adresse `addr`.
    ///
    /// # Errors
    ///
    /// Rend [`Fault::OutOfBounds`] si `addr` est hors de `0..=255` ; la
    /// mémoire n'est alors pas modifiée.
    pub fn store(&mut self, addr: i64, value: i64) -> Result<(), Fault> {
        match usize::try_from(addr) {
            Ok(index) => match self.cells.get_mut(index) {
                Some(cell) => {
                    *cell = value;
                    Ok(())
                }
                None => Err(Fault::OutOfBounds),
            },
            Err(_) => Err(Fault::OutOfBounds),
        }
    }
}

impl Default for Memory {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::{MEMORY_SIZE, Memory};
    use crate::fault::Fault;

    #[test]
    fn a_new_memory_is_all_zeros() {
        let memory = Memory::new();
        assert_eq!(memory.load(0), Ok(0));
        assert_eq!(memory.load(255), Ok(0));
    }

    #[test]
    fn store_then_load_at_both_ends() {
        let mut memory = Memory::new();
        memory.store(0, -1).unwrap();
        memory.store(255, i64::MAX).unwrap();
        assert_eq!(memory.load(0), Ok(-1));
        assert_eq!(memory.load(255), Ok(i64::MAX));
    }

    #[test]
    fn a_memory_gives_back_the_cells_it_was_made_from() {
        let mut cells = [0; MEMORY_SIZE];
        cells[0] = 42;
        cells[255] = -1;
        let memory = Memory::from_cells(cells);
        assert_eq!(memory.load(0), Ok(42));
        assert_eq!(memory.load(255), Ok(-1));
        assert_eq!(memory.cells(), cells);
    }

    #[test]
    fn addresses_outside_0_to_255_are_out_of_bounds() {
        let mut memory = Memory::new();
        for addr in [-1, 256, i64::MIN, i64::MAX] {
            assert_eq!(memory.load(addr), Err(Fault::OutOfBounds));
            assert_eq!(memory.store(addr, 9), Err(Fault::OutOfBounds));
        }
        assert_eq!(memory, Memory::new());
    }
}
