//! Tests du décodeur : les trois fautes de B.2 dans l'ordre, et la lecture des opérandes

use std::fs;
use std::path::Path;

use pbc::{DecodeError, Instruction as I, Program, decode_at};

#[test]
fn pc_at_or_past_the_end_is_out_of_range() {
    let code = [0x00];
    assert_eq!(decode_at(&code, 0), Ok(I::Halt));
    assert_eq!(decode_at(&code, 1), Err(DecodeError::PcOutOfRange));
    assert_eq!(decode_at(&code, usize::MAX), Err(DecodeError::PcOutOfRange));
    assert_eq!(decode_at(&[], 0), Err(DecodeError::PcOutOfRange));
}

#[test]
fn unknown_opcode_on_the_last_byte_is_bad_opcode_not_truncated() {
    // Étape 2 avant étape 3 : on ne cherche pas l'opérande d'un octet inconnu.
    assert_eq!(decode_at(&[0x00, 0xFF], 1), Err(DecodeError::BadOpcode));
}

#[test]
fn every_cut_inside_an_operand_is_truncated() {
    for byte in 0..=255_u8 {
        let full = [byte, 0, 0];
        if let Ok(instruction) = decode_at(&full, 0) {
            let size = instruction.size();
            for cut in 1..size {
                assert_eq!(
                    decode_at(&full[..cut], 0),
                    Err(DecodeError::Truncated),
                    "{instruction:?} coupée à {cut} octet(s)"
                );
            }
            // À sa taille exacte, l'instruction se décode : `size()` et le
            // décodeur lisent le même nombre d'octets.
            assert_eq!(decode_at(&full[..size], 0), Ok(instruction));
        }
    }
}

#[test]
fn operands_are_big_endian_and_signed_where_b3_says_so() {
    assert_eq!(decode_at(&[0x01, 0x12, 0x34], 0), Ok(I::PushC(0x1234)));
    assert_eq!(decode_at(&[0x01, 0xFF, 0xFF], 0), Ok(I::PushC(65_535)));
    assert_eq!(decode_at(&[0x02, 0xFF, 0xFE], 0), Ok(I::PushI(-2)));
    assert_eq!(decode_at(&[0x40, 0xFF, 0xFD], 0), Ok(I::Jmp(-3)));
    assert_eq!(decode_at(&[0x33, 0xFF], 0), Ok(I::Store(255)));
}

#[test]
fn decoding_ignores_what_comes_before() {
    // `PUSHI16 67` s'écrit `02 00 43` : chaque octet de son opérande se
    // décode seul, comme si un saut y avait atterri (A.3).
    let code = [0x02, 0x00, 0x43];
    assert_eq!(decode_at(&code, 1), Ok(I::Halt));
    assert_eq!(decode_at(&code, 2), Ok(I::JumpDest));
}

#[test]
fn every_address_of_every_corpus_program_decodes_without_panic() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/corpus");
    for entry in fs::read_dir(&dir).unwrap() {
        let bytes = fs::read(entry.unwrap().path()).unwrap();
        if let Ok(program) = Program::load(&bytes) {
            let code = program.code();
            for pc in 0..code.len() {
                assert_ne!(decode_at(code, pc), Err(DecodeError::PcOutOfRange));
            }
            assert_eq!(decode_at(code, code.len()), Err(DecodeError::PcOutOfRange));
        }
    }
}
