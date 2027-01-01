//! Le match : deux robots jouent chacun leur tour (annexe E)

use pbc::Program;
use vm::{Machine, Memory, Outcome};

use crate::world::World;

/// Le gaz dont dispose un robot à chaque tour (E.2).
const GAS_BUDGET: u16 = 1000;

/// Un joueur : son programme, et sa mémoire qu'il garde d'un tour à l'autre.
#[derive(Debug)]
pub struct Player {
    program: Program,
    memory: Memory,
    machine: Machine,
}

impl Player {
    /// Un joueur qui suit `program`, avec une mémoire vide.
    #[must_use]
    pub fn new(program: Program) -> Self {
        Self {
            program,
            memory: Memory::new(),
            machine: Machine::new(GAS_BUDGET),
        }
    }

    /// Joue un tour. Une faute annule tout ce que le robot a fait (E.2).
    fn play_turn(&mut self, world: &mut World) {
        let world_before = world.clone();
        let memory_before = self.memory.clone();

        let result = self.machine.run(&self.program, &mut self.memory, world);

        let finished = matches!(result, Ok(Outcome { fault: None, .. }));
        if !finished {
            *world = world_before;
            self.memory = memory_before;
        }
        world.end_turn();
    }
}

/// Joue la partie entière, et rend le monde tel qu'il est à la fin.
#[must_use]
pub fn play(mut world: World, mut first: Player, mut second: Player) -> World {
    while play_round(&mut world, &mut first, &mut second) {}
    world
}

/// Joue un tour de chaque robot, et dit si la partie continue.
pub fn play_round(world: &mut World, first: &mut Player, second: &mut Player) -> bool {
    first.play_turn(world);
    world.swap();
    second.play_turn(world);
    world.swap();
    world.next_turn()
}

#[cfg(test)]
mod tests {
    use pbc::Program;

    use super::{Player, play};
    use crate::agent::Agent;
    use crate::board::{Board, Cell};
    use crate::world::World;

    /// Ne fait rien : `HALT`.
    const IDLER: [u8; 1] = [0x00];

    /// Ramasse s'il y a de la ressource ici, sinon va à l'est.
    const COLLECTOR: [u8; 18] = [
        0x60, 4, // SENSE 4 : combien de ressource ici ?
        0x41, 0, 6, // JZ : rien ? je saute au JUMPDEST
        0x02, 0, 0, 0x61, 1, 0x00, // ramasser, fini
        0x43, // JUMPDEST
        0x02, 0, 1, 0x61, 0, 0x00, // aller à l'est, fini
    ];

    /// Va à l'est, puis vide une pile déjà vide : c'est une faute.
    const CLUMSY: [u8; 7] = [0x02, 0, 1, 0x61, 0, 0x03, 0x03];

    fn player(code: &[u8]) -> Player {
        let mut file = b"PBC1\x01\x00\x00\x00".to_vec();
        file.extend(u32::try_from(code.len()).unwrap().to_be_bytes());
        file.extend(code);
        Player::new(Program::load(&file).unwrap())
    }

    /// Le premier robot est en haut à gauche, le second juste en dessous. Il y
    /// a 5 de ressource à droite du premier.
    fn world(turns_max: i64) -> World {
        let board = Board::new(vec![
            vec![Cell::Free(0), Cell::Free(5), Cell::Free(0)],
            vec![Cell::Free(0), Cell::Free(0), Cell::Free(0)],
        ]);
        let first = Agent::new(0, 0, 0, 100);
        let second = Agent::new(1, 0, 1, 100);
        World::new(board, first, second, turns_max)
    }

    #[test]
    fn a_collector_beats_an_idler() {
        let end = play(world(10), player(&COLLECTOR), player(&IDLER));
        let (collector, idler) = end.robots();
        assert_eq!((collector.x, collector.carried), (2, 5));
        // 10 tours, plus 2 déplacements réussis.
        assert_eq!((collector.energy, idler.energy), (88, 90));
        assert_eq!(end.winner(), Some(0));
    }

    #[test]
    fn a_fault_cancels_the_move() {
        let end = play(world(3), player(&CLUMSY), player(&IDLER));
        let (clumsy, _) = end.robots();
        assert_eq!((clumsy.x, clumsy.energy), (0, 97));
        assert_eq!(end.winner(), None);
    }

    #[test]
    fn the_game_stops_when_the_robots_run_out_of_energy() {
        let end = play(world(500), player(&IDLER), player(&IDLER));
        let (first, second) = end.robots();
        assert_eq!((first.energy, second.energy), (0, 0));
    }
}
