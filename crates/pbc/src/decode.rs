//! Décodage d'une instruction à une adresse du code (B.2, étapes 1 à 3)

use crate::instructions::Instruction as I;

/// Pourquoi aucune instruction n'a pu être lue à l'adresse demandée.
///
/// Ce sont les fautes des étapes 1 à 3 du cycle B.2, dans l'ordre où la
/// spécification les teste.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    /// Étape 1 : l'adresse est hors du code.
    PcOutOfRange,
    /// Étape 2 : l'octet lu n'est pas un opcode de B.3.
    BadOpcode,
    /// Étape 3 : le code s'arrête avant la fin de l'opérande.
    Truncated,
}

/// Décode l'instruction qui commence à l'adresse `pc` de `code`.
///
/// Seuls l'octet à `pc` et ceux de son opérande sont lus : ce qui précède ne
/// compte pas (A.3). Un saut peut donc reprendre le décodage au milieu d'une
/// opérande.
///
/// # Errors
///
/// Rend la faute de la première étape de B.2 qui échoue : `PcOutOfRange`,
/// puis `BadOpcode`, puis `Truncated`.
///
/// # Examples
///
/// ```
/// use pbc::{DecodeError, Instruction, decode_at};
///
/// // `PUSHI16 67` : l'octet de poids faible de l'opérande vaut `0x43`.
/// let code = [0x02, 0x00, 0x43];
/// assert_eq!(decode_at(&code, 0), Ok(Instruction::PushI(67)));
/// assert_eq!(decode_at(&code, 2), Ok(Instruction::JumpDest));
/// assert_eq!(decode_at(&code, 3), Err(DecodeError::PcOutOfRange));
/// ```
pub fn decode_at(code: &[u8], pc: usize) -> Result<I, DecodeError> {
    // Étape 1. `.get(pc..)` rend `None` si `pc` dépasse la fin, et une tranche
    // vide si `pc` vaut exactement la longueur : aucun des deux n'a d'opcode.
    let (opcode, operand) = match code.get(pc..) {
        Some([opcode, operand @ ..]) => (*opcode, operand),
        _ => return Err(DecodeError::PcOutOfRange),
    };
    // Étapes 2 et 3. L'opérande n'est lue qu'une fois l'opcode reconnu : un
    // octet inconnu en fin de code rend `BadOpcode`, jamais `Truncated`.
    let instruction = match opcode {
        0x00 => I::Halt,
        0x01 => I::PushC(u16::from_be_bytes(two_bytes(operand)?)),
        0x02 => I::PushI(i16::from_be_bytes(two_bytes(operand)?)),
        0x03 => I::Pop,
        0x04 => I::Dup,
        0x05 => I::Swap,
        0x06 => I::Over,
        0x07 => I::Rot,
        0x08 => I::PushCx,
        0x10 => I::Add,
        0x11 => I::Sub,
        0x12 => I::Mul,
        0x13 => I::Div,
        0x14 => I::Mod,
        0x15 => I::Neg,
        0x20 => I::Eq,
        0x21 => I::Lt,
        0x22 => I::Gt,
        0x23 => I::Not,
        0x24 => I::And,
        0x25 => I::Or,
        0x26 => I::Xor,
        0x27 => I::Shl,
        0x28 => I::Shr,
        0x29 => I::BNot,
        0x2D => I::Sar,
        0x30 => I::LoadX,
        0x31 => I::StoreX,
        0x32 => I::Load(one_byte(operand)?),
        0x33 => I::Store(one_byte(operand)?),
        0x40 => I::Jmp(i16::from_be_bytes(two_bytes(operand)?)),
        0x41 => I::Jz(i16::from_be_bytes(two_bytes(operand)?)),
        0x42 => I::Jnz(i16::from_be_bytes(two_bytes(operand)?)),
        0x43 => I::JumpDest,
        0x44 => I::JmpX,
        0x50 => I::Call(i16::from_be_bytes(two_bytes(operand)?)),
        0x51 => I::Ret,
        0x52 => I::CallX,
        0x60 => I::Sense(one_byte(operand)?),
        0x61 => I::Act(one_byte(operand)?),
        0x70 => I::Rand,
        0x71 => I::Gas,
        0xF0 => I::Trace,
        _ => return Err(DecodeError::BadOpcode),
    };
    Ok(instruction)
}

/// Le premier octet de l'opérande, ou `Truncated` s'il n'y en a pas.
fn one_byte(operand: &[u8]) -> Result<u8, DecodeError> {
    match operand {
        [a, ..] => Ok(*a),
        _ => Err(DecodeError::Truncated),
    }
}

/// Les deux premiers octets de l'opérande, ou `Truncated` s'il en manque.
fn two_bytes(operand: &[u8]) -> Result<[u8; 2], DecodeError> {
    match operand {
        [a, b, ..] => Ok([*a, *b]),
        _ => Err(DecodeError::Truncated),
    }
}

#[cfg(test)]
mod tests {
    use super::{DecodeError, decode_at};

    #[test]
    fn exactly_43_bytes_are_opcodes_and_each_decodes_to_itself() {
        let mut valid = 0;
        for byte in 0..=255_u8 {
            // Deux octets nuls suivent : aucune opérande n'est tronquée.
            match decode_at(&[byte, 0, 0], 0) {
                Ok(instruction) => {
                    assert_eq!(instruction.opcode(), byte);
                    valid += 1;
                }
                Err(error) => assert_eq!(error, DecodeError::BadOpcode, "octet {byte:#04x}"),
            }
        }
        assert_eq!(valid, 43);
    }
}
