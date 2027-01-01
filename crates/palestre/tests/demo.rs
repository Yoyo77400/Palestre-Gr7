//! La commande `palestre match`, lancée comme le ferait le jury

use std::io;
use std::process::{Command, Output};

/// Lance `palestre match` avec ces deux robots du dossier `agents/`.
fn palestre_match(first: &str, second: &str) -> io::Result<Output> {
    let agents = concat!(env!("CARGO_MANIFEST_DIR"), "/../../agents");
    Command::new(env!("CARGO_BIN_EXE_palestre"))
        .arg("match")
        .arg(format!("{agents}/{first}"))
        .arg(format!("{agents}/{second}"))
        .output()
}

#[test]
fn the_collector_beats_the_idler() {
    let output = palestre_match("collector.pbc", "idler.pbc").unwrap();
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success());
    assert!(text.ends_with("gagnant : robot 0\n"), "{text}");
}

#[test]
fn the_same_match_always_gives_the_same_text() {
    let once = palestre_match("collector.pbc", "idler.pbc").unwrap();
    let twice = palestre_match("collector.pbc", "idler.pbc").unwrap();
    assert_eq!(once.stdout, twice.stdout);
}

#[test]
fn a_missing_robot_is_an_error_and_not_a_crash() {
    let output = palestre_match("nobody.pbc", "idler.pbc").unwrap();
    assert_eq!(output.status.code(), Some(1));
}
