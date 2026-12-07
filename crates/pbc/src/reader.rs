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
    pub(crate) fn new(bytes: &'a [u8]) -> Self {
        Self { rest: bytes }
    }

    /// Prend les `n` octets suivants, ou rend `Truncated` s'il en reste moins.
    pub(crate) fn take(&mut self, n: usize) -> Result<&'a [u8], LoadError> {
        // `.get` rend `None` au lieu de paniquer quand la plage dépasse (D-002).
        match (self.rest.get(..n), self.rest.get(n..)) {
            (Some(head), Some(tail)) => {
                self.rest = tail;
                Ok(head)
            }
            _ => Err(LoadError::Truncated),
        }
    }

    /// Lit un `u8`.
    pub(crate) fn u8(&mut self) -> Result<u8, LoadError> {
        match self.take(1)? {
            &[a] => Ok(a),
            _ => Err(LoadError::Truncated),
        }
    }

    /// Lit un `u16` gros-boutiste.
    pub(crate) fn u16(&mut self) -> Result<u16, LoadError> {
        match self.take(2)? {
            &[a, b] => Ok(u16::from_be_bytes([a, b])),
            _ => Err(LoadError::Truncated),
        }
    }

    /// Lit un `u32` gros-boutiste.
    pub(crate) fn u32(&mut self) -> Result<u32, LoadError> {
        match self.take(4)? {
            &[a, b, c, d] => Ok(u32::from_be_bytes([a, b, c, d])),
            _ => Err(LoadError::Truncated),
        }
    }

    /// Lit un `i64` gros-boutiste.
    pub(crate) fn i64(&mut self) -> Result<i64, LoadError> {
        match self.take(8)? {
            &[a, b, c, d, e, f, g, h] => Ok(i64::from_be_bytes([a, b, c, d, e, f, g, h])),
            _ => Err(LoadError::Truncated),
        }
    }

    /// Le nombre d'octets pas encore lus.
    pub(crate) fn remaining(&self) -> usize {
        self.rest.len()
    }
}
