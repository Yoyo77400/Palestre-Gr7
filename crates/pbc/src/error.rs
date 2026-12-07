//! Erreurs de chargement d'un fichier `.pbc` (annexe A.2)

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
    pub fn name(self) -> &'static str {
        "BadHeader"
    }
}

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
