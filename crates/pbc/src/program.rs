//! Un programme PBC chargé et validé (annexe A.1)

use crate::error::LoadError;
use crate::reader::Reader;

/// Les quatre octets qui ouvrent tout fichier `.pbc`.
const MAGIC: [u8; 4] = *b"PBC1";
/// La seule version acceptée en v1.
const VERSION: u8 = 0x01;
/// Les drapeaux doivent valoir zéro en v1.
const FLAGS: u8 = 0x00;
/// Le nombre maximal de constantes.
const MAX_CONSTANTS: u16 = 4095;
/// La taille maximale du code, en octets.
const MAX_CODE_LEN: u32 = 65_535;

/// Un programme dont le format a été vérifié.
///
/// On ne l'obtient que par [`Program::load`] : un `Program` qui existe est donc
/// toujours valide, et la machine n'a pas à revérifier son en-tête.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    constants: Vec<i64>,
    code: Vec<u8>,
}

impl Program {
    /// Lit et valide un fichier `.pbc` complet.
    ///
    /// # Errors
    ///
    /// Rend une [`LoadError`] si un champ viole l'annexe A.1, si le fichier
    /// s'arrête trop tôt, ou s'il reste des octets après le code.
    pub fn load(bytes: &[u8]) -> Result<Self, LoadError> {
        let mut reader = Reader::new(bytes);

        if reader.take(MAGIC.len())? != MAGIC.as_slice() {
            return Err(LoadError::BadMagic);
        }

        let version = reader.u8()?;
        if version != VERSION {
            return Err(LoadError::BadVersion(version));
        }

        let flags = reader.u8()?;
        if flags != FLAGS {
            return Err(LoadError::BadFlags(flags));
        }

        let const_count = reader.u16()?;
        if const_count > MAX_CONSTANTS {
            return Err(LoadError::TooManyConstants(const_count));
        }
        // Allocation bornée : `const_count` vaut au plus 4095 ici.
        let mut constants = Vec::with_capacity(usize::from(const_count));
        for _ in 0..const_count {
            constants.push(reader.i64()?);
        }

        let code_len = reader.u32()?;
        if !(1..=MAX_CODE_LEN).contains(&code_len) {
            return Err(LoadError::BadCodeLength(code_len));
        }
        let code_len = usize::try_from(code_len).map_err(|_| LoadError::BadCodeLength(code_len))?;
        let code = reader.take(code_len)?.to_vec();

        let extra = reader.remaining();
        if extra > 0 {
            return Err(LoadError::TrailingBytes(extra));
        }

        Ok(Self { constants, code })
    }

    /// La table des constantes, dans l'ordre du fichier.
    #[must_use]
    pub fn constants(&self) -> &[i64] {
        &self.constants
    }

    /// Les octets du code.
    #[must_use]
    pub fn code(&self) -> &[u8] {
        &self.code
    }
}
