//! interface en ligne de commande
#![forbid(unsafe_code)]

use std::process::ExitCode;
use std::{env, fs};

use arena::{Agent, Board, Cell, Player, World, play_round};
use pbc::Program;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();

    let result = match words.as_slice() {
        ["match", first, second] => run_match(first, second),
        _ => Err("usage : palestre match <robot0.pbc> <robot1.pbc>".to_owned()),
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

/// Fait s'affronter deux robots, et affiche chaque tour puis le gagnant.
fn run_match(first: &str, second: &str) -> Result<(), String> {
    let mut first = load(first)?;
    let mut second = load(second)?;
    let mut world = demo_world();

    for turn in 1.. {
        let goes_on = play_round(&mut world, &mut first, &mut second);
        let (a, b) = world.robots();
        println!("tour {turn:>2} | {} | {}", describe(a), describe(b));
        if !goes_on {
            break;
        }
    }

    match world.winner() {
        Some(id) => println!("gagnant : robot {id}"),
        None => println!("match nul"),
    }
    Ok(())
}

/// Lit un fichier `.pbc` et en fait un joueur.
fn load(path: &str) -> Result<Player, String> {
    let bytes = fs::read(path).map_err(|error| format!("{path} : {error}"))?;
    let program = Program::load(&bytes).map_err(|error| format!("{path} : {}", error.name()))?;
    Ok(Player::new(program))
}

/// Le terrain de démonstration : 5 colonnes, 3 lignes, 12 tours.
fn demo_world() -> World {
    let free = Cell::Free(0);
    let board = Board::new(vec![
        vec![free, Cell::Free(5), free, Cell::Free(8), free],
        vec![free, Cell::Wall, free, Cell::Wall, free],
        vec![free, free, free, free, free],
    ]);
    let first = Agent::new(0, 0, 0, 100);
    let second = Agent::new(1, 0, 2, 100);
    World::new(board, first, second, 12)
}

/// Un robot en une ligne.
fn describe(robot: &Agent) -> String {
    format!(
        "robot {} en ({}, {}), énergie {:>3}, porte {:>2}",
        robot.id, robot.x, robot.y, robot.energy, robot.carried
    )
}
