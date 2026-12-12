//! Coût en gaz de chaque instruction (B.3, D.1)

use pbc::Instruction as I;

/// Gaz à prélever avant d'exécuter `instruction` (B.2, étape 4).
///
/// C'est la colonne « Gaz » de B.3, appliquée telle quelle : elle n'est ni
/// monotone ni intuitive, et c'est voulu (D.1). Le `match` est exhaustif :
/// une instruction ajoutée sans coût empêche la compilation.
///
/// Le coût est un `u16` comme le budget d'un tour (B.1).
///
/// # Examples
///
/// ```
/// use pbc::Instruction;
///
/// assert_eq!(vm::gas::cost(Instruction::Halt), 0);
/// assert_eq!(vm::gas::cost(Instruction::Act(0)), 12);
/// ```
#[must_use]
pub const fn cost(instruction: I) -> u16 {
    match instruction {
        I::Halt => 0,
        I::PushC(_) => 1,
        I::PushI(_) => 1,
        I::Pop => 1,
        I::Dup => 1,
        I::Swap => 1,
        I::Over => 1,
        I::Rot => 1,
        I::PushCx => 2,
        I::Add => 2,
        I::Sub => 2,
        I::Mul => 2,
        I::Div => 7,
        I::Mod => 7,
        I::Neg => 2,
        I::Eq => 2,
        I::Lt => 2,
        I::Gt => 2,
        I::Not => 2,
        I::And => 2,
        I::Or => 2,
        I::Xor => 4,
        I::Shl => 3,
        I::Shr => 6,
        I::BNot => 2,
        I::Sar => 6,
        I::LoadX => 4,
        I::StoreX => 5,
        I::Load(_) => 3,
        I::Store(_) => 4,
        I::Jmp(_) => 2,
        I::Jz(_) => 2,
        I::Jnz(_) => 2,
        I::JumpDest => 1,
        I::JmpX => 3,
        I::Call(_) => 6,
        I::Ret => 4,
        I::CallX => 7,
        I::Sense(_) => 8,
        I::Act(_) => 12,
        I::Rand => 5,
        I::Gas => 2,
        I::Trace => 1,
    }
}

#[cfg(test)]
mod tests {
    use super::cost;
    use pbc::{Instruction as I, decode_at};

    /// La colonne « Gaz » de B.3, recopiée par octet d'opcode et non par nom
    /// de variante : une variante mal nommée ne peut pas masquer une erreur.
    const B3: [(u8, u16); 43] = [
        (0x00, 0),
        (0x01, 1),
        (0x02, 1),
        (0x03, 1),
        (0x04, 1),
        (0x05, 1),
        (0x06, 1),
        (0x07, 1),
        (0x08, 2),
        (0x10, 2),
        (0x11, 2),
        (0x12, 2),
        (0x13, 7),
        (0x14, 7),
        (0x15, 2),
        (0x20, 2),
        (0x21, 2),
        (0x22, 2),
        (0x23, 2),
        (0x24, 2),
        (0x25, 2),
        (0x26, 4),
        (0x27, 3),
        (0x28, 6),
        (0x29, 2),
        (0x2D, 6),
        (0x30, 4),
        (0x31, 5),
        (0x32, 3),
        (0x33, 4),
        (0x40, 2),
        (0x41, 2),
        (0x42, 2),
        (0x43, 1),
        (0x44, 3),
        (0x50, 6),
        (0x51, 4),
        (0x52, 7),
        (0x60, 8),
        (0x61, 12),
        (0x70, 5),
        (0x71, 2),
        (0xF0, 1),
    ];

    #[test]
    fn costs_match_b3_byte_by_byte() {
        for (byte, gas) in B3 {
            let instruction = decode_at(&[byte, 0, 0], 0).unwrap();
            assert_eq!(cost(instruction), gas, "{instruction:?}");
        }
    }

    #[test]
    fn costs_agree_with_the_sums_the_spec_states() {
        // E.3 : `SENSE 8`, `PUSHI16 2`, `AND` teste l'est pour onze unités.
        assert_eq!(cost(I::Sense(8)) + cost(I::PushI(2)) + cost(I::And), 11);
        // E.3 : chaque direction suivante en coûte quatre (`DUP`, `PUSHI16`, `AND`).
        assert_eq!(cost(I::Dup) + cost(I::PushI(4)) + cost(I::And), 4);
        // E.3 : sans `AND`, un `DIV` et un `MOD`, soit quatorze unités.
        assert_eq!(cost(I::Div) + cost(I::Mod), 14);
        // D.1 : la forme à adresse constante coûte un de moins.
        assert_eq!(cost(I::Load(0)) + 1, cost(I::LoadX));
        assert_eq!(cost(I::Store(0)) + 1, cost(I::StoreX));
        // D.1 : la table n'est pas monotone.
        assert!(cost(I::StoreX) > cost(I::LoadX));
        assert!(cost(I::Shr) > cost(I::Shl));
    }
}
