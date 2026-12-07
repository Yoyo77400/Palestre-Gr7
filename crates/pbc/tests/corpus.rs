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
        if REFUSED.contains(&name.as_str()) {
            assert_eq!(result.map_err(LoadError::name), Err("BadHeader"), "{name}");
        } else {
            assert!(result.is_ok(), "{name} : {result:?}");
        }
        seen += 1;
    }
    assert_eq!(seen, 65, "le corpus public compte 65 programmes");
}

/// Un générateur pseudo-aléatoire minuscule (xorshift64), pour rester sans dépendance.
struct Xorshift(u64);

impl Xorshift {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0.wrapping_shl(13);
        self.0 ^= self.0.wrapping_shr(7);
        self.0 ^= self.0.wrapping_shl(17);
        self.0
    }
}

#[test]
fn random_bytes_never_panic() {
    let mut rng = Xorshift(0x5EED_CAFE);
    for _ in 0..20_000 {
        let len = usize::try_from(rng.next() % 96).unwrap();
        let bytes: Vec<u8> = (0..len).map(|_| rng.next().to_be_bytes()[0]).collect();
        // Seule compte l'absence de panic : le résultat peut être Ok ou Err.
        let _ = Program::load(&bytes);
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
