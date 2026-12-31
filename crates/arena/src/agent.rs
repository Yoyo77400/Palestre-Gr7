//! Un robot : où il est, et ce qu'il a (annexe E)

/// Un robot sur le plateau.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Agent {
    /// Son numéro.
    pub id: i64,
    /// Sa colonne.
    pub x: i64,
    /// Sa ligne.
    pub y: i64,
    /// Son énergie : à zéro, il est mort.
    pub energy: i64,
    /// La ressource qu'il porte : c'est son score.
    pub carried: i64,
}

impl Agent {
    /// Un robot posé en `(x, y)`, qui ne porte rien.
    #[must_use]
    pub fn new(id: i64, x: i64, y: i64, energy: i64) -> Self {
        Self {
            id,
            x,
            y,
            energy,
            carried: 0,
        }
    }

    /// Est-il encore en vie ?
    #[must_use]
    pub fn is_alive(&self) -> bool {
        self.energy > 0
    }

    /// La case voisine dans cette direction, ou `None` si elle n'existe pas.
    ///
    /// `0` nord, `1` est, `2` sud, `3` ouest (E.4).
    #[must_use]
    pub fn neighbor(&self, direction: i64) -> Option<(i64, i64)> {
        match direction {
            0 => Some((self.x, self.y.wrapping_sub(1))),
            1 => Some((self.x.wrapping_add(1), self.y)),
            2 => Some((self.x, self.y.wrapping_add(1))),
            3 => Some((self.x.wrapping_sub(1), self.y)),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Agent;

    #[test]
    fn north_goes_up_and_east_goes_right() {
        let robot = Agent::new(0, 5, 5, 100);
        assert_eq!(robot.neighbor(0), Some((5, 4)));
        assert_eq!(robot.neighbor(1), Some((6, 5)));
        assert_eq!(robot.neighbor(2), Some((5, 6)));
        assert_eq!(robot.neighbor(3), Some((4, 5)));
        assert_eq!(robot.neighbor(4), None);
    }

    #[test]
    fn a_robot_without_energy_is_dead() {
        assert!(Agent::new(0, 0, 0, 1).is_alive());
        assert!(!Agent::new(0, 0, 0, 0).is_alive());
    }
}
