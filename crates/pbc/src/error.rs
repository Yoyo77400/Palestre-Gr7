//! Erreurs de chargement d'un fichier `.pbc` (annexe A.2)

use core::fmt;

/// Pourquoi un fichier `.pbc` a été refusé au chargement.
///
/// Toutes les variantes portent le même nom observable, `BadHeader` (A.2, B.5) :
/// le détail sert seulement au diagnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadError {
    /// Le fichier s'arrête au milieu d'un champ.
    Truncated,
    /// Les quatre premiers octets ne valent pas `PBC1`.
    BadMagic,
    /// La version n'est pas `0x01`.
    BadVersion(u8),
    /// Les drapeaux ne valent pas `0x00`.
    BadFlags(u8),
    /// `const_count` dépasse 4095.
    TooManyConstants(u16),
    /// `code_len` n'est pas dans `1..=65535`.
    BadCodeLength(u32),
    /// Des octets restent après le code.
    TrailingBytes(usize),
}

impl LoadError {
    /// Le nom de la faute tel que l'écrit la spécification (B.5).
    #[must_use]
    pub const fn name(self) -> &'static str {
        "BadHeader"
    }
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Truncated => write!(f, "fichier tronqué"),
            Self::BadMagic => write!(f, "magic différent de PBC1"),
            Self::BadVersion(v) => write!(f, "version {v:#04x}, attendu 0x01"),
            Self::BadFlags(v) => write!(f, "drapeaux {v:#04x}, attendu 0x00"),
            Self::TooManyConstants(n) => write!(f, "{n} constantes, maximum 4095"),
            Self::BadCodeLength(n) => write!(f, "code de {n} octets, attendu 1 à 65535"),
            Self::TrailingBytes(n) => write!(f, "{n} octet(s) en trop après le code"),
        }
    }
}

impl std::error::Error for LoadError {}

#[cfg(test)]
mod tests {
    use super::LoadError;

    #[test]
    fn every_variant_is_named_bad_header() {
        let all = [
            LoadError::Truncated,
            LoadError::BadMagic,
            LoadError::BadVersion(2),
            LoadError::BadFlags(1),
            LoadError::TooManyConstants(4096),
            LoadError::BadCodeLength(0),
            LoadError::TrailingBytes(1),
        ];
        for error in all {
            assert_eq!(error.name(), "BadHeader");
        }
    }
}
