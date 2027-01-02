//! Lire et écrire une trame : un type, une longueur, un contenu (K.2)

use std::io::{self, ErrorKind, Read, Write};

/// La taille maximale du contenu envoyé par un client (K.2).
pub const MAX_PAYLOAD: u32 = 98_307;

/// Le type d'une trame, avec son octet (K.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Le client se présente.
    Open = 0x11,
    /// Le serveur est prêt.
    Ready = 0x12,
    /// Le client envoie un programme.
    Submit = 0x13,
    /// Le serveur donne le numéro de session.
    Session = 0x14,
    /// Le client demande une exécution.
    Exec = 0x15,
    /// Le serveur demande la valeur d'un capteur.
    Sense = 0x16,
    /// Le client répond à `Sense`.
    Sensed = 0x17,
    /// Le serveur demande une action.
    Act = 0x18,
    /// Le client répond à `Act`.
    Acted = 0x19,
    /// Le serveur demande un tirage.
    Rand = 0x1A,
    /// Le client répond à `Rand`.
    Drew = 0x1B,
    /// Le serveur donne le résultat de l'exécution.
    Result = 0x1C,
    /// Le serveur signale une erreur.
    Error = 0x1D,
}

impl Kind {
    /// Le type qui correspond à cet octet, ou `None` s'il n'existe pas.
    #[must_use]
    pub const fn from_byte(byte: u8) -> Option<Self> {
        match byte {
            0x11 => Some(Self::Open),
            0x12 => Some(Self::Ready),
            0x13 => Some(Self::Submit),
            0x14 => Some(Self::Session),
            0x15 => Some(Self::Exec),
            0x16 => Some(Self::Sense),
            0x17 => Some(Self::Sensed),
            0x18 => Some(Self::Act),
            0x19 => Some(Self::Acted),
            0x1A => Some(Self::Rand),
            0x1B => Some(Self::Drew),
            0x1C => Some(Self::Result),
            0x1D => Some(Self::Error),
            _ => None,
        }
    }
}

/// Une trame reçue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    /// Son type.
    pub kind: Kind,
    /// Son contenu : du JSON, ou les octets du `.pbc` pour `Submit`.
    pub payload: Vec<u8>,
}

/// Pourquoi une trame n'a pas pu être lue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameError {
    /// Type inconnu ou contenu trop long : le client a droit à un `bad_frame`.
    BadFrame,
    /// La connexion a coupé en pleine trame : on ferme sans rien dire (K.8).
    Cut,
}

/// Lit la prochaine trame, ou `None` si le client a fini proprement.
///
/// # Errors
///
/// Rend une [`FrameError`] si la trame est refusée ou coupée.
pub fn read_frame(reader: &mut impl Read) -> Result<Option<Frame>, FrameError> {
    let mut kind = [0; 1];
    match reader.read_exact(&mut kind) {
        Ok(()) => {}
        // plus rien à lire avant même le premier octet : le client est juste parti
        Err(error) if error.kind() == ErrorKind::UnexpectedEof => return Ok(None),
        Err(_) => return Err(FrameError::Cut),
    }
    let kind = Kind::from_byte(u8::from_be_bytes(kind)).ok_or(FrameError::BadFrame)?;

    let mut len = [0; 4];
    reader.read_exact(&mut len).map_err(|_| FrameError::Cut)?;
    let len = u32::from_be_bytes(len);
    // on vérifie avant le `vec!`, sinon un client relou nous fait réserver 4 Go
    if len > MAX_PAYLOAD {
        return Err(FrameError::BadFrame);
    }

    let mut payload = vec![0; len as usize];
    reader
        .read_exact(&mut payload)
        .map_err(|_| FrameError::Cut)?;
    Ok(Some(Frame { kind, payload }))
}

/// Écrit une trame.
///
/// # Errors
///
/// Rend l'erreur d'écriture, par exemple si le client est parti.
pub fn write_frame(writer: &mut impl Write, kind: Kind, payload: &[u8]) -> io::Result<()> {
    let len = u32::try_from(payload.len()).map_err(io::Error::other)?;
    // on colle tout dans un seul envoi, c'est plus rapide que trois petits
    let mut bytes = vec![kind as u8];
    bytes.extend(len.to_be_bytes());
    bytes.extend(payload);
    writer.write_all(&bytes)?;
    writer.flush()
}

#[cfg(test)]
mod tests {
    use super::{Frame, FrameError, Kind, MAX_PAYLOAD, read_frame, write_frame};

    /// Lit une trame dans ces octets, comme si un client les envoyait.
    fn read(mut bytes: &[u8]) -> Result<Option<Frame>, FrameError> {
        read_frame(&mut bytes)
    }

    /// Une trame `Submit` qui annonce `len`, suivie de `sent` octets.
    fn submit(len: u32, sent: usize) -> Vec<u8> {
        let mut bytes = vec![0x13];
        bytes.extend(len.to_be_bytes());
        bytes.extend(vec![7; sent]);
        bytes
    }

    #[test]
    fn only_the_thirteen_types_of_k3_exist() {
        for byte in 0..=255_u8 {
            let known = (0x11..=0x1D).contains(&byte);
            assert_eq!(Kind::from_byte(byte).is_some(), known);
            if let Some(kind) = Kind::from_byte(byte) {
                assert_eq!(kind as u8, byte);
            }
        }
    }

    #[test]
    fn a_frame_is_written_as_type_length_payload() {
        let mut bytes = Vec::new();
        write_frame(&mut bytes, Kind::Rand, b"{}").unwrap();
        assert_eq!(bytes, [0x1A, 0, 0, 0, 2, b'{', b'}']);
    }

    #[test]
    fn two_frames_in_a_row_are_read_back_then_it_is_over() {
        let mut bytes = Vec::new();
        write_frame(&mut bytes, Kind::Open, b"{\"proto\":1}").unwrap();
        write_frame(&mut bytes, Kind::Submit, b"").unwrap();

        let mut reader = bytes.as_slice();
        let first = read_frame(&mut reader).unwrap().unwrap();
        assert_eq!(first.kind, Kind::Open);
        assert_eq!(first.payload, b"{\"proto\":1}");
        let second = read_frame(&mut reader).unwrap().unwrap();
        assert_eq!(second.kind, Kind::Submit);
        assert_eq!(second.payload, b"");
        assert_eq!(read_frame(&mut reader), Ok(None));
    }

    #[test]
    fn an_unknown_type_is_a_bad_frame() {
        assert_eq!(read(&[0x10, 0, 0, 0, 0]), Err(FrameError::BadFrame));
        assert_eq!(read(&[0x1E, 0, 0, 0, 0]), Err(FrameError::BadFrame));
    }

    #[test]
    fn the_biggest_payload_passes_and_one_more_byte_does_not() {
        let frame = read(&submit(MAX_PAYLOAD, 98_307)).unwrap().unwrap();
        assert_eq!(frame.payload.len(), 98_307);
        // rien derrière la longueur : si on la vérifiait trop tard, on aurait `Cut`
        assert_eq!(read(&submit(MAX_PAYLOAD + 1, 0)), Err(FrameError::BadFrame));
        assert_eq!(read(&submit(u32::MAX, 0)), Err(FrameError::BadFrame));
    }

    #[test]
    fn a_frame_cut_anywhere_is_not_a_normal_end() {
        let bytes = submit(3, 3);
        assert_eq!(read(&[]), Ok(None));
        for end in 1..bytes.len() {
            assert_eq!(read(&bytes[..end]), Err(FrameError::Cut), "coupé à {end}");
        }
        assert!(read(&bytes).unwrap().is_some());
    }
}
