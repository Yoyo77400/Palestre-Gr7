//! Le chargeur face au corpus public et à des octets quelconques
//!
//! `tests/corpus/` contient les `program.pbc` du corpus public de la
//! spécification, un fichier par cas, renommé d'après le répertoire du cas.

use std::fs;
use std::path::Path;

use pbc::{LoadError, Program};

/// Les cas du corpus dont `case.toml` porte `load_error = "BadHeader"`.
const REFUSED: [&str; 3] = [
    "001-header-bad-magic",
    "002-header-nonzero-flags",
    "003-header-trailing-byte",
];

#[test]
fn corpus_loads_except_the_header_cases() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/corpus");
    let mut seen = 0;
    for entry in fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_stem().unwrap().to_str().unwrap().to_owned();
        let result = Program::load(&fs::read(&path).unwrap());
        match result {
            Ok(_) => assert!(
                !REFUSED.contains(&name.as_str()),
                "{name} aurait dû être refusé"
            ),
            Err(error) => {
                assert!(
                    REFUSED.contains(&name.as_str()),
                    "{name} refusé : {error:?}"
                );
                assert_eq!(error.name(), "BadHeader");
            }
        }
        seen += 1;
    }
    assert_eq!(seen, 65, "le corpus public compte 65 programmes");
}

#[test]
fn every_two_byte_file_never_panics() {
    // Les 65 536 fichiers de deux octets possibles : aucun ne doit faire paniquer.
    for first in 0..=255_u8 {
        for second in 0..=255_u8 {
            assert_eq!(Program::load(&[first, second]), Err(LoadError::Truncated));
        }
    }
}

#[test]
fn every_single_byte_change_of_a_valid_file_never_panics() {
    let valid = fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/corpus/201-stack-everyday-shuffles.pbc"),
    )
    .unwrap();
    for position in 0..valid.len() {
        for value in [0x00, 0x01, 0x7F, 0x80, 0xFF] {
            let mut bytes = valid.clone();
            bytes[position] = value;
            let _ = Program::load(&bytes);
        }
    }
}
