//! Enum des 43 instructions de la spécification 1.9.0 et leur opérande (B.3)

/// Une instruction PBC décodée, avec son opérande éventuelle.
///
/// Les variantes suivent l'ordre du tableau B.3 de la spécification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Instruction {
    /// `0x00` — fin normale du tour.
    Halt,
    /// `0x01` — empile `constants[k]`.
    PushC(u16),
    /// `0x02` — empile l'immédiat `n`, étendu en signe.
    PushI(i16),
    /// `0x03` — dépile le sommet.
    Pop,
    /// `0x04` — duplique le sommet.
    Dup,
    /// `0x05` — échange les deux valeurs du sommet.
    Swap,
    /// `0x06` — recopie la deuxième valeur au sommet.
    Over,
    /// `0x07` — rotation des trois valeurs du sommet.
    Rot,
    /// `0x08` — empile `constants[k]`, l'index `k` étant dépilé.
    PushCx,
    /// `0x10` — addition enveloppante.
    Add,
    /// `0x11` — soustraction enveloppante.
    Sub,
    /// `0x12` — multiplication enveloppante.
    Mul,
    /// `0x13` — division tronquée vers zéro.
    Div,
    /// `0x14` — reste de la division, du signe du dividende.
    Mod,
    /// `0x15` — négation enveloppante.
    Neg,
    /// `0x20` — égalité, rend `0` ou `1`.
    Eq,
    /// `0x21` — comparaison signée `a < b`.
    Lt,
    /// `0x22` — comparaison signée `a > b`.
    Gt,
    /// `0x23` — négation **logique** : `1` si la valeur vaut `0`.
    Not,
    /// `0x24` — et bit à bit.
    And,
    /// `0x25` — ou bit à bit.
    Or,
    /// `0x26` — ou exclusif bit à bit.
    Xor,
    /// `0x27` — décalage **logique** à gauche.
    Shl,
    /// `0x28` — décalage **logique** à droite.
    Shr,
    /// `0x29` — complément à un, **bit à bit**.
    BNot,
    /// `0x2D` — décalage **arithmétique** à droite.
    Sar,
    /// `0x30` — lit `mem[addr]`, l'adresse étant dépilée.
    LoadX,
    /// `0x31` — écrit `mem[addr]`, l'adresse étant dépilée.
    StoreX,
    /// `0x32` — lit `mem[k]`, l'adresse `k` étant l'opérande.
    ///
    /// Un `u8` couvre exactement `0..=255` : l'adresse ne peut pas sortir de
    /// la mémoire (B.5).
    Load(u8),
    /// `0x33` — écrit `mem[k]`, l'adresse `k` étant l'opérande.
    Store(u8),
    /// `0x40` — saut relatif.
    Jmp(i16),
    /// `0x41` — saut relatif si la valeur dépilée vaut `0`.
    Jz(i16),
    /// `0x42` — saut relatif si la valeur dépilée est différente de `0`.
    Jnz(i16),
    /// `0x43` — marque une cible de saut valide, sans autre effet.
    JumpDest,
    /// `0x44` — saut à la cible absolue dépilée.
    JmpX,
    /// `0x50` — empile l'adresse de retour, puis saut relatif.
    Call(i16),
    /// `0x51` — dépile l'adresse de retour et y saute.
    Ret,
    /// `0x52` — empile l'adresse de retour, puis saut à la cible absolue dépilée.
    CallX,
    /// `0x60` — lit le capteur `k`.
    Sense(u8),
    /// `0x61` — exécute l'action `k` sur l'argument dépilé.
    Act(u8),
    /// `0x70` — empile une valeur tirée par l'environnement.
    Rand,
    /// `0x71` — empile le gaz restant du tour.
    Gas,
    /// `0xF0` — ajoute la valeur dépilée à la trace du tour.
    Trace,
}

impl Instruction {
    /// Taille de l'instruction en octets : l'opcode, plus son opérande.
    ///
    /// Le `match` est exhaustif : ajouter une instruction sans lui donner de
    /// taille empêche la compilation.
    #[must_use]
    pub const fn size(self) -> usize {
        match self {
            Self::PushC(_)
            | Self::PushI(_)
            | Self::Jmp(_)
            | Self::Jz(_)
            | Self::Jnz(_)
            | Self::Call(_) => 3,
            Self::Load(_) | Self::Store(_) | Self::Sense(_) | Self::Act(_) => 2,
            Self::Halt
            | Self::Pop
            | Self::Dup
            | Self::Swap
            | Self::Over
            | Self::Rot
            | Self::PushCx
            | Self::Add
            | Self::Sub
            | Self::Mul
            | Self::Div
            | Self::Mod
            | Self::Neg
            | Self::Eq
            | Self::Lt
            | Self::Gt
            | Self::Not
            | Self::And
            | Self::Or
            | Self::Xor
            | Self::Shl
            | Self::Shr
            | Self::BNot
            | Self::Sar
            | Self::LoadX
            | Self::StoreX
            | Self::JumpDest
            | Self::JmpX
            | Self::Ret
            | Self::CallX
            | Self::Rand
            | Self::Gas
            | Self::Trace => 1,
        }
    }

    /// Octet d'opcode de l'instruction, tel que défini par le tableau B.3.
    #[must_use]
    pub const fn opcode(self) -> u8 {
        match self {
            Self::Halt => 0x00,
            Self::PushC(_) => 0x01,
            Self::PushI(_) => 0x02,
            Self::Pop => 0x03,
            Self::Dup => 0x04,
            Self::Swap => 0x05,
            Self::Over => 0x06,
            Self::Rot => 0x07,
            Self::PushCx => 0x08,
            Self::Add => 0x10,
            Self::Sub => 0x11,
            Self::Mul => 0x12,
            Self::Div => 0x13,
            Self::Mod => 0x14,
            Self::Neg => 0x15,
            Self::Eq => 0x20,
            Self::Lt => 0x21,
            Self::Gt => 0x22,
            Self::Not => 0x23,
            Self::And => 0x24,
            Self::Or => 0x25,
            Self::Xor => 0x26,
            Self::Shl => 0x27,
            Self::Shr => 0x28,
            Self::BNot => 0x29,
            Self::Sar => 0x2D,
            Self::LoadX => 0x30,
            Self::StoreX => 0x31,
            Self::Load(_) => 0x32,
            Self::Store(_) => 0x33,
            Self::Jmp(_) => 0x40,
            Self::Jz(_) => 0x41,
            Self::Jnz(_) => 0x42,
            Self::JumpDest => 0x43,
            Self::JmpX => 0x44,
            Self::Call(_) => 0x50,
            Self::Ret => 0x51,
            Self::CallX => 0x52,
            Self::Sense(_) => 0x60,
            Self::Act(_) => 0x61,
            Self::Rand => 0x70,
            Self::Gas => 0x71,
            Self::Trace => 0xF0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Instruction as I;

    /// Les 43 instructions de B.3, dans l'ordre du tableau.
    /// Les opérandes valent `0` : seules la variante et son opcode comptent ici.
    const ALL: [I; 43] = [
        I::Halt,
        I::PushC(0),
        I::PushI(0),
        I::Pop,
        I::Dup,
        I::Swap,
        I::Over,
        I::Rot,
        I::PushCx,
        I::Add,
        I::Sub,
        I::Mul,
        I::Div,
        I::Mod,
        I::Neg,
        I::Eq,
        I::Lt,
        I::Gt,
        I::Not,
        I::And,
        I::Or,
        I::Xor,
        I::Shl,
        I::Shr,
        I::BNot,
        I::Sar,
        I::LoadX,
        I::StoreX,
        I::Load(0),
        I::Store(0),
        I::Jmp(0),
        I::Jz(0),
        I::Jnz(0),
        I::JumpDest,
        I::JmpX,
        I::Call(0),
        I::Ret,
        I::CallX,
        I::Sense(0),
        I::Act(0),
        I::Rand,
        I::Gas,
        I::Trace,
    ];

    #[test]
    fn opcodes_are_unique() {
        let mut seen = [false; 256];
        for instruction in ALL {
            let code = usize::from(instruction.opcode());
            assert!(
                !seen[code],
                "opcode {code:#04x} en double : {instruction:?}"
            );
            seen[code] = true;
        }
    }

    #[test]
    fn sizes_match_operand_width() {
        for instruction in ALL {
            let expected = match instruction {
                I::PushC(_) | I::PushI(_) | I::Jmp(_) | I::Jz(_) | I::Jnz(_) | I::Call(_) => 3,
                I::Load(_) | I::Store(_) | I::Sense(_) | I::Act(_) => 2,
                _ => 1,
            };
            assert_eq!(instruction.size(), expected, "{instruction:?}");
        }
    }

    #[test]
    fn opcodes_match_spec() {
        assert_eq!(I::Halt.opcode(), 0x00);
        assert_eq!(I::PushCx.opcode(), 0x08);
        assert_eq!(I::Neg.opcode(), 0x15);
        assert_eq!(I::BNot.opcode(), 0x29);
        assert_eq!(I::Sar.opcode(), 0x2D);
        assert_eq!(I::LoadX.opcode(), 0x30);
        assert_eq!(I::StoreX.opcode(), 0x31);
        assert_eq!(I::Load(0).opcode(), 0x32);
        assert_eq!(I::Store(0).opcode(), 0x33);
        assert_eq!(I::JumpDest.opcode(), 0x43);
        assert_eq!(I::CallX.opcode(), 0x52);
        assert_eq!(I::Act(0).opcode(), 0x61);
        assert_eq!(I::Trace.opcode(), 0xF0);
    }
}
