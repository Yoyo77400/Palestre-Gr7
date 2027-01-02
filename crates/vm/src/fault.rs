//! Les fautes d'exécution d'un tour (B.5)

use pbc::DecodeError;

/// Pourquoi un tour s'est interrompu.
///
/// Ce sont quinze des seize fautes de B.5, dans l'ordre de la liste. La
/// seizième, `BadHeader`, est une erreur de chargement : elle est portée par
/// [`pbc::LoadError`] et ne peut pas apparaître pendant un tour (D-003).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    /// L'index de constante est hors de la table (`CONST`, `CONSTX`).
    BadConst,
    /// L'octet à `pc` n'est pas un opcode de B.3.
    BadOpcode,
    /// Le code s'arrête avant la fin de l'opérande.
    Truncated,
    /// `pc` est hors du code.
    PcOutOfRange,
    /// La cible d'un saut est hors du code, ou ne porte pas `JUMPDEST` (B.4).
    BadJump,
    /// L'instruction dépile plus de valeurs que la pile n'en contient.
    StackUnderflow,
    /// La pile de données dépasserait 64 valeurs.
    StackOverflow,
    /// La pile d'appels dépasserait 16 adresses de retour.
    CallStackOverflow,
    /// `RETURN` sans appel en cours.
    CallStackUnderflow,
    /// Le gaz restant ne couvre pas le coût de l'instruction.
    OutOfGas,
    /// Division ou reste par zéro.
    DivByZero,
    /// L'adresse mémoire dépilée est hors de `0..=255`.
    OutOfBounds,
    /// Le capteur demandé n'existe pas.
    BadSensor,
    /// L'action demandée n'existe pas.
    BadAction,
    /// Deuxième `ACT` du même tour.
    AlreadyActed,
}

impl Fault {
    /// Les quinze fautes, dans l'ordre de B.5.
    const ALL: [Self; 15] = [
        Self::BadConst,
        Self::BadOpcode,
        Self::Truncated,
        Self::PcOutOfRange,
        Self::BadJump,
        Self::StackUnderflow,
        Self::StackOverflow,
        Self::CallStackOverflow,
        Self::CallStackUnderflow,
        Self::OutOfGas,
        Self::DivByZero,
        Self::OutOfBounds,
        Self::BadSensor,
        Self::BadAction,
        Self::AlreadyActed,
    ];

    /// La faute qui porte ce nom, ou `None` si aucune ne s'appelle comme ça.
    ///
    /// `BadHeader` rend `None` : c'est une erreur de chargement, pas une faute
    /// d'exécution (K.3).
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        // on réutilise `name()`, comme ça les noms sont écrits qu'une fois
        Self::ALL.into_iter().find(|fault| fault.name() == name)
    }

    /// Le nom de la faute, chaîne exacte et normative de B.5.
    ///
    /// C'est elle qui s'écrit dans le champ `fault` d'un `RESULT` (K.3).
    ///
    /// # Examples
    ///
    /// ```
    /// assert_eq!(vm::Fault::OutOfGas.name(), "OutOfGas");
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

/// Les trois premières étapes de B.2 : une instruction illisible devient la
/// faute du même nom.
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
    use super::Fault as F;
    use pbc::{DecodeError, LoadError};

    #[test]
    fn a_decode_error_becomes_the_fault_of_the_same_name() {
        assert_eq!(F::from(DecodeError::PcOutOfRange), F::PcOutOfRange);
        assert_eq!(F::from(DecodeError::BadOpcode), F::BadOpcode);
        assert_eq!(F::from(DecodeError::Truncated), F::Truncated);
    }

    /// La liste de B.5, recopiée dans son ordre.
    const B5: [&str; 16] = [
        "BadHeader",
        "BadConst",
        "BadOpcode",
        "Truncated",
        "PcOutOfRange",
        "BadJump",
        "StackUnderflow",
        "StackOverflow",
        "CallStackOverflow",
        "CallStackUnderflow",
        "OutOfGas",
        "DivByZero",
        "OutOfBounds",
        "BadSensor",
        "BadAction",
        "AlreadyActed",
    ];

    #[test]
    fn every_fault_is_found_back_by_its_name_except_bad_header() {
        for name in B5 {
            let found = F::from_name(name).map(F::name);
            let expected = if name == "BadHeader" {
                None
            } else {
                Some(name)
            };
            assert_eq!(found, expected);
        }
        assert_eq!(F::from_name("outofgas"), None);
    }

    #[test]
    fn load_error_and_fault_together_name_the_sixteen_faults_of_b5() {
        let ours = [
            LoadError::BadMagic.name(),
            F::BadConst.name(),
            F::BadOpcode.name(),
            F::Truncated.name(),
            F::PcOutOfRange.name(),
            F::BadJump.name(),
            F::StackUnderflow.name(),
            F::StackOverflow.name(),
            F::CallStackOverflow.name(),
            F::CallStackUnderflow.name(),
            F::OutOfGas.name(),
            F::DivByZero.name(),
            F::OutOfBounds.name(),
            F::BadSensor.name(),
            F::BadAction.name(),
            F::AlreadyActed.name(),
        ];
        assert_eq!(ours, B5);
    }
}
