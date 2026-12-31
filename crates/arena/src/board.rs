//! Le plateau : des cases libres et des murs (annexe E)

/// Ce qu'il y a sur une case.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cell {
    /// Un mur : personne ne peut y aller.
    Wall,
    /// Une case libre, avec sa quantité de ressource.
    Free(i64),
}

/// Le plateau de jeu : des lignes de cases.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Board {
    cells: Vec<Vec<Cell>>,
}

impl Board {
    /// Un plateau fait de ces lignes, de haut en bas.
    #[must_use]
    pub fn new(cells: Vec<Vec<Cell>>) -> Self {
        Self { cells }
    }

    /// La case `(x, y)`, ou `None` si elle est hors du plateau.
    #[must_use]
    pub fn cell(&self, x: i64, y: i64) -> Option<Cell> {
        let row = self.cells.get(usize::try_from(y).ok()?)?;
        row.get(usize::try_from(x).ok()?).copied()
    }

    /// La ressource en `(x, y)` : `0` sur un mur ou hors du plateau.
    #[must_use]
    pub fn resource(&self, x: i64, y: i64) -> i64 {
        match self.cell(x, y) {
            Some(Cell::Free(n)) => n,
            _ => 0,
        }
    }

    /// Ajoute `amount` à la ressource en `(x, y)`, ou en retire s'il est négatif.
    pub fn add_resource(&mut self, x: i64, y: i64, amount: i64) {
        let (Ok(x), Ok(y)) = (usize::try_from(x), usize::try_from(y)) else {
            return;
        };
        if let Some(Cell::Free(n)) = self.cells.get_mut(y).and_then(|row| row.get_mut(x)) {
            *n = n.wrapping_add(amount);
        }
    }

    /// La dernière colonne et la dernière ligne : `(x_max, y_max)`.
    #[must_use]
    pub fn max(&self) -> (i64, i64) {
        let width = self.cells.first().map_or(0, Vec::len);
        let height = self.cells.len();
        (last_index(width), last_index(height))
    }
}

/// Le dernier index d'une liste de `len` éléments.
fn last_index(len: usize) -> i64 {
    i64::try_from(len.saturating_sub(1)).unwrap_or(i64::MAX)
}

#[cfg(test)]
mod tests {
    use super::{Board, Cell};

    #[test]
    fn a_cell_is_read_by_column_then_row() {
        let board = Board::new(vec![
            vec![Cell::Free(0), Cell::Wall],
            vec![Cell::Free(5), Cell::Free(0)],
        ]);
        assert_eq!(board.cell(1, 0), Some(Cell::Wall));
        assert_eq!(board.cell(0, 1), Some(Cell::Free(5)));
        assert_eq!(board.cell(2, 0), None);
        assert_eq!(board.cell(-1, 0), None);
    }
}
