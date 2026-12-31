//! Le monde vu par le robot qui joue : le plateau et les deux robots

use vm::{Action, Environment, Fault, Unavailable};

use crate::agent::Agent;
use crate::board::{Board, Cell};

/// Le monde pendant le tour d'un robot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct World {
    board: Board,
    /// Le robot qui joue.
    me: Agent,
    /// Son adversaire.
    other: Agent,
    /// Le tour en cours, à partir de 1.
    turn: i64,
    /// Le nombre de tours de la partie.
    turns_max: i64,
}

impl World {
    /// Un monde où `me` est le robot qui joue.
    #[must_use]
    pub fn new(board: Board, me: Agent, other: Agent, turns_max: i64) -> Self {
        Self {
            board,
            me,
            other,
            turn: 1,
            turns_max,
        }
    }

    /// `SENSE 8` : les directions bloquées par un mur ou par le bord.
    #[must_use]
    pub fn walls(&self) -> i64 {
        self.mask(|x, y| !matches!(self.board.cell(x, y), Some(Cell::Free(_))))
    }

    /// `SENSE 9` : les directions où il y a de la ressource.
    #[must_use]
    pub fn resources(&self) -> i64 {
        self.mask(|x, y| matches!(self.board.cell(x, y), Some(Cell::Free(n)) if n > 0))
    }

    /// `SENSE 13` : la direction où se trouve l'adversaire, s'il est vivant.
    #[must_use]
    pub fn agents(&self) -> i64 {
        self.mask(|x, y| self.other.is_alive() && self.other.x == x && self.other.y == y)
    }

    /// `SENSE 7` : le nombre de cases jusqu'à l'adversaire, `-1` s'il est mort.
    #[must_use]
    pub fn distance(&self) -> i64 {
        if !self.other.is_alive() {
            return -1;
        }
        let dx = self.me.x.wrapping_sub(self.other.x).wrapping_abs();
        let dy = self.me.y.wrapping_sub(self.other.y).wrapping_abs();
        dx.wrapping_add(dy)
    }

    /// `MOVE` : avance d'une case, et dit si c'était possible.
    fn go(&mut self, direction: i64) -> bool {
        let Some((x, y)) = self.me.neighbor(direction) else {
            return false;
        };
        let free = matches!(self.board.cell(x, y), Some(Cell::Free(_)));
        let occupied = self.other.is_alive() && self.other.x == x && self.other.y == y;
        if !free || occupied {
            return false;
        }
        self.me.x = x;
        self.me.y = y;
        self.me.energy = self.me.energy.wrapping_sub(1);
        true
    }

    /// Un nombre où chaque direction qui passe `test` allume son bit.
    fn mask(&self, test: impl Fn(i64, i64) -> bool) -> i64 {
        let mut mask = 0;
        for (direction, bit) in [(0, 1), (1, 2), (2, 4), (3, 8)] {
            if let Some((x, y)) = self.me.neighbor(direction)
                && test(x, y)
            {
                mask |= bit;
            }
        }
        mask
    }
}

impl Environment for World {
    fn sense(&mut self, sensor: u8) -> Result<Result<i64, Fault>, Unavailable> {
        let value = match sensor {
            0 => self.me.x,
            1 => self.me.y,
            2 => self.me.energy,
            3 => self.me.carried,
            4 => self.board.resource(self.me.x, self.me.y),
            5 => self.turn,
            6 => self.me.id,
            7 => self.distance(),
            8 => self.walls(),
            9 => self.resources(),
            10 => self.board.max().0,
            11 => self.board.max().1,
            12 => self.turns_max,
            13 => self.agents(),
            _ => return Ok(Err(Fault::BadSensor)),
        };
        Ok(Ok(value))
    }

    fn act(&mut self, action: Action, arg: i64) -> Result<bool, Unavailable> {
        let ok = match action {
            Action::Move => self.go(arg),
            _ => false, // PROVISOIRE : ramasser, déposer et manger.
        };
        Ok(ok)
    }

    fn rand(&mut self) -> Result<i64, Unavailable> {
        Ok(0) // PROVISOIRE : pas encore de hasard.
    }
}

#[cfg(test)]
mod tests {
    use vm::{Action, Environment, Fault};

    use super::World;
    use crate::agent::Agent;
    use crate::board::{Board, Cell};

    /// Le robot est en haut à gauche, l'adversaire à sa droite, sur 5 de
    /// ressource. Il y a un mur en dessous.
    fn world(other_energy: i64) -> World {
        let board = Board::new(vec![
            vec![Cell::Free(0), Cell::Free(5)],
            vec![Cell::Wall, Cell::Free(0)],
        ]);
        let me = Agent::new(0, 0, 0, 100);
        let other = Agent::new(1, 1, 0, other_energy);
        World::new(board, me, other, 500)
    }

    #[test]
    fn the_edge_counts_as_a_wall() {
        // nord (1) + sud (4) + ouest (8)
        assert_eq!(world(100).walls(), 13);
    }

    #[test]
    fn resources_and_the_other_robot_are_seen_to_the_east() {
        assert_eq!(world(100).resources(), 2);
        assert_eq!(world(100).agents(), 2);
    }

    #[test]
    fn each_sensor_answers_its_question() {
        let mut world = world(80);
        // x, y, énergie, porté, ressource ici, tour, numéro, distance, murs,
        // ressources, x_max, y_max, tours, adversaire
        let expected = [0, 0, 100, 0, 0, 1, 0, 1, 13, 2, 1, 1, 500, 2];
        for (sensor, value) in (0..).zip(expected) {
            assert_eq!(world.sense(sensor), Ok(Ok(value)), "capteur {sensor}");
        }
        assert_eq!(world.sense(14), Ok(Err(Fault::BadSensor)));
    }

    #[test]
    fn a_dead_robot_is_not_seen() {
        assert_eq!(world(0).agents(), 0);
        assert_eq!(world(0).distance(), -1);
    }

    #[test]
    fn moving_changes_the_position_and_costs_one_energy() {
        let mut world = world(0); // adversaire mort : l'est est libre
        assert_eq!(world.act(Action::Move, 1), Ok(true));
        assert_eq!((world.me.x, world.me.y), (1, 0));
        assert_eq!(world.me.energy, 99);
    }

    #[test]
    fn a_blocked_move_fails_and_changes_nothing() {
        let mut world = world(100);
        // bord, adversaire vivant, mur, bord, direction inconnue
        for direction in [0, 1, 2, 3, 9] {
            assert_eq!(world.act(Action::Move, direction), Ok(false));
        }
        assert_eq!((world.me.x, world.me.y), (0, 0));
        assert_eq!(world.me.energy, 100);
    }
}
