//! Lecture pas à pas d'une suite d'octets, sans jamais lire hors limites

use crate::error::LoadError;

/// Un curseur sur les octets pas encore lus d'un fichier.
///
/// Chaque lecture vérifie d'abord qu'il reste assez d'octets ; sinon elle rend
/// [`LoadError::Truncated`] au lieu de paniquer. Les entiers sont gros-boutistes
/// (spécification, §0).
pub(crate) struct Reader<'a> {
    rest: &'a [u8],
}

impl<'a> Reader<'a> {
    /// Un curseur placé au début de `bytes`.
    pub(crate) const fn new(bytes: &'a [u8]) -> Self {
        Self { rest: bytes }
    }

    /// Prend les `n` octets suivants.
    pub(crate) fn take(&mut self, n: usize) -> Result<&'a [u8], LoadError> {
        let (head, tail) = self.rest.split_at_checked(n).ok_or(LoadError::Truncated)?;
        self.rest = tail;
        Ok(head)
    }

    /// Prend les `N` octets suivants sous forme de tableau.
    fn array<const N: usize>(&mut self) -> Result<[u8; N], LoadError> {
        let bytes = self.take(N)?;
        <[u8; N]>::try_from(bytes).map_err(|_| LoadError::Truncated)
    }

    /// Lit un `u8`.
    pub(crate) fn u8(&mut self) -> Result<u8, LoadError> {
        self.array().map(u8::from_be_bytes)
    }

    /// Lit un `u16` gros-boutiste.
    pub(crate) fn u16(&mut self) -> Result<u16, LoadError> {
        self.array().map(u16::from_be_bytes)
    }

    /// Lit un `u32` gros-boutiste.
    pub(crate) fn u32(&mut self) -> Result<u32, LoadError> {
        self.array().map(u32::from_be_bytes)
    }

    /// Lit un `i64` gros-boutiste.
    pub(crate) fn i64(&mut self) -> Result<i64, LoadError> {
        self.array().map(i64::from_be_bytes)
    }

    /// Le nombre d'octets pas encore lus.
    pub(crate) const fn remaining(&self) -> usize {
        self.rest.len()
    }
}
