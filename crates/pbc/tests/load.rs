//! Tests du chargeur : un cas par règle de l'annexe A.1

use pbc::{LoadError, Program};

/// Construit un fichier `.pbc` à partir de ses constantes et de son code.
///
/// Les tailles trop grandes pour leur champ sont plafonnées : les tests qui
/// veulent un en-tête hors limites l'écrivent à la main avec [`header`].
fn file(constants: &[i64], code: &[u8]) -> Vec<u8> {
    let const_count = u16::try_from(constants.len()).unwrap_or(u16::MAX);
    let code_len = u32::try_from(code.len()).unwrap_or(u32::MAX);
    let mut out = header(const_count);
    for c in constants {
        out.extend_from_slice(&c.to_be_bytes());
    }
    out.extend_from_slice(&code_len.to_be_bytes());
    out.extend_from_slice(code);
    out
}

/// Un en-tête valide jusqu'à `const_count` inclus.
fn header(const_count: u16) -> Vec<u8> {
    let mut out = b"PBC1\x01\x00".to_vec();
    out.extend_from_slice(&const_count.to_be_bytes());
    out
}

#[test]
fn loads_a_minimal_program() {
    let program = Program::load(&file(&[], &[0x00])).unwrap();
    assert!(program.constants().is_empty());
    assert_eq!(program.code(), [0x00]);
}

#[test]
fn keeps_constants_in_file_order() {
    let program = Program::load(&file(&[-1, 0, i64::MAX, i64::MIN], &[0x00])).unwrap();
    assert_eq!(program.constants(), [-1, 0, i64::MAX, i64::MIN]);
}

#[test]
fn accepts_4095_constants() {
    let program = Program::load(&file(&[7; 4095], &[0x00])).unwrap();
    assert_eq!(program.constants().len(), 4095);
}

#[test]
fn accepts_65535_bytes_of_code() {
    let program = Program::load(&file(&[], &[0x00; 65_535])).unwrap();
    assert_eq!(program.code().len(), 65_535);
}

#[test]
fn rejects_a_bad_magic() {
    let mut bytes = file(&[], &[0x00]);
    bytes[3] = b'2';
    assert_eq!(Program::load(&bytes), Err(LoadError::BadMagic));
}

#[test]
fn rejects_another_version() {
    let mut bytes = file(&[], &[0x00]);
    bytes[4] = 0x02;
    assert_eq!(Program::load(&bytes), Err(LoadError::BadVersion(0x02)));
}

#[test]
fn rejects_nonzero_flags() {
    let mut bytes = file(&[], &[0x00]);
    bytes[5] = 0x01;
    assert_eq!(Program::load(&bytes), Err(LoadError::BadFlags(0x01)));
}

#[test]
fn rejects_4096_constants() {
    assert_eq!(
        Program::load(&header(4096)),
        Err(LoadError::TooManyConstants(4096))
    );
}

#[test]
fn rejects_empty_code() {
    assert_eq!(
        Program::load(&file(&[], &[])),
        Err(LoadError::BadCodeLength(0))
    );
}

#[test]
fn rejects_code_longer_than_65535() {
    let mut bytes = header(0);
    bytes.extend_from_slice(&65_536_u32.to_be_bytes());
    assert_eq!(Program::load(&bytes), Err(LoadError::BadCodeLength(65_536)));
}

#[test]
fn rejects_a_trailing_byte() {
    let mut bytes = file(&[], &[0x00]);
    bytes.push(0x00);
    assert_eq!(Program::load(&bytes), Err(LoadError::TrailingBytes(1)));
}

#[test]
fn rejects_every_truncation_of_a_valid_file() {
    let bytes = file(&[1, 2, 3], &[0x02, 0x00, 0x07, 0x00]);
    for len in 0..bytes.len() {
        assert_eq!(
            Program::load(&bytes[..len]),
            Err(LoadError::Truncated),
            "longueur {len}"
        );
    }
}
