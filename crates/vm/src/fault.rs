//! Fautes d'exécution d'un tour (B.5)

use pbc::DecodeError;

/// Pourquoi un tour s'est arrêté avant `HALT`.
///
/// Quinze des seize fautes de B.5. La seizième, `BadHeader`, est une erreur de
/// chargement : c'est `pbc::LoadError` (D-003), elle ne peut pas arriver ici.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    /// Index de constante hors de la table.
    BadConst,
    /// Octet qui n'est pas une instruction.
    BadOpcode,
    /// Opérande coupé par la fin du code.
    Truncated,
    /// `pc` en dehors du code.
    PcOutOfRange,
    /// Cible de saut hors du code ou sans `JUMPDEST`.
    BadJump,
    /// Dépilement sur une pile vide.
    StackUnderflow,
    /// Empilement sur une pile pleine (64).
    StackOverflow,
    /// Trop d'appels imbriqués (16).
    CallStackOverflow,
    /// `RET` sans `CALL`.
    CallStackUnderflow,
    /// Plus assez de gaz pour l'instruction.
    OutOfGas,
    /// Division ou modulo par zéro.
    DivByZero,
    /// Adresse mémoire hors de `0..=255`.
    OutOfBounds,
    /// Capteur inconnu.
    BadSensor,
    /// Action inconnue.
    BadAction,
    /// Deuxième action dans le même tour.
    AlreadyActed,
}

impl Fault {
    /// Le nom de la faute tel que l'écrit la spécification (B.5).
    ///
    /// # Examples
    ///
    /// ```
    /// assert_eq!(vm::Fault::DivByZero.name(), "DivByZero");
    /// ```
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::BadConst => "BadConst",
            Self::BadOpcode => "BadOpcode",
            Self::Truncated => "Truncated",
            Self::PcOutOfRange => "PcOutOfRange",
            Self::BadJump => "BadJump",
            Self::StackUnderflow => "StackUnderflow",
            Self::StackOverflow => "StackOverflow",
            Self::CallStackOverflow => "CallStackOverflow",
            Self::CallStackUnderflow => "CallStackUnderflow",
            Self::OutOfGas => "OutOfGas",
            Self::DivByZero => "DivByZero",
            Self::OutOfBounds => "OutOfBounds",
            Self::BadSensor => "BadSensor",
            Self::BadAction => "BadAction",
            Self::AlreadyActed => "AlreadyActed",
        }
    }
}

/// Les trois refus du décodeur sont trois fautes du cycle B.2 (étapes 1 à 3).
impl From<DecodeError> for Fault {
    fn from(error: DecodeError) -> Self {
        match error {
            DecodeError::PcOutOfRange => Self::PcOutOfRange,
            DecodeError::BadOpcode => Self::BadOpcode,
            DecodeError::Truncated => Self::Truncated,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Fault;
    use pbc::DecodeError;

    #[test]
    fn names_are_the_exact_strings_of_b5() {
        let all = [
            (Fault::BadConst, "BadConst"),
            (Fault::BadOpcode, "BadOpcode"),
            (Fault::Truncated, "Truncated"),
            (Fault::PcOutOfRange, "PcOutOfRange"),
            (Fault::BadJump, "BadJump"),
            (Fault::StackUnderflow, "StackUnderflow"),
            (Fault::StackOverflow, "StackOverflow"),
            (Fault::CallStackOverflow, "CallStackOverflow"),
            (Fault::CallStackUnderflow, "CallStackUnderflow"),
            (Fault::OutOfGas, "OutOfGas"),
            (Fault::DivByZero, "DivByZero"),
            (Fault::OutOfBounds, "OutOfBounds"),
            (Fault::BadSensor, "BadSensor"),
            (Fault::BadAction, "BadAction"),
            (Fault::AlreadyActed, "AlreadyActed"),
        ];
        assert_eq!(all.len(), 15);
        for (fault, name) in all {
            assert_eq!(fault.name(), name);
        }
    }

    #[test]
    fn decode_errors_become_faults() {
        assert_eq!(Fault::from(DecodeError::PcOutOfRange), Fault::PcOutOfRange);
        assert_eq!(Fault::from(DecodeError::BadOpcode), Fault::BadOpcode);
        assert_eq!(Fault::from(DecodeError::Truncated), Fault::Truncated);
    }
}
