//! Lire et écrire une trame : un type, une longueur, un contenu (K.2)

use std::io::{self, ErrorKind, Read, Write};

/// La taille maximale du contenu envoyé par un client (K.2).
pub const MAX_PAYLOAD_LENGTH: u32 = 98_307;

/// Le type d'un message, avec son octet (K.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageType {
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

impl MessageType {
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
    pub message_type: MessageType,
    /// Son contenu : du JSON, ou les octets du `.pbc` pour `Submit`.
    pub payload: Vec<u8>,
}

/// Pourquoi une trame n'a pas pu être lue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameError {
    /// Type inconnu ou contenu trop long : le client a droit à un `bad_frame`.
    BadFrame,
    /// La connexion a coupé en pleine trame : on ferme sans rien dire (K.8).
    ConnectionCut,
}

/// Lit la prochaine trame, ou `None` si le client a fini proprement.
///
/// # Errors
///
/// Rend une [`FrameError`] si la trame est refusée ou coupée.
pub fn read_frame(reader: &mut impl Read) -> Result<Option<Frame>, FrameError> {
    let mut type_byte = [0; 1];
    match reader.read_exact(&mut type_byte) {
        Ok(()) => {}
        // plus rien à lire avant même le premier octet : le client est juste parti
        Err(error) if error.kind() == ErrorKind::UnexpectedEof => return Ok(None),
        Err(_) => return Err(FrameError::ConnectionCut),
    }
    let message_type = MessageType::from_byte(type_byte[0]).ok_or(FrameError::BadFrame)?;

    let mut length_bytes = [0; 4];
    read_or_cut(reader, &mut length_bytes)?;
    let length = u32::from_be_bytes(length_bytes);
    // on vérifie avant le `vec!`, sinon un client relou nous fait réserver 4 Go
    if length > MAX_PAYLOAD_LENGTH {
        return Err(FrameError::BadFrame);
    }

    let mut payload = vec![0; length as usize];
    read_or_cut(reader, &mut payload)?;
    Ok(Some(Frame {
        message_type,
        payload,
    }))
}

/// Remplit `buffer` en entier. S'il manque des octets, la connexion a coupé.
fn read_or_cut(reader: &mut impl Read, buffer: &mut [u8]) -> Result<(), FrameError> {
    reader
        .read_exact(buffer)
        .map_err(|_| FrameError::ConnectionCut)
}

/// Écrit une trame.
///
/// # Errors
///
/// Rend l'erreur d'écriture, par exemple si le client est parti.
pub fn write_frame(
    writer: &mut impl Write,
    message_type: MessageType,
    payload: &[u8],
) -> io::Result<()> {
    let length = u32::try_from(payload.len()).map_err(io::Error::other)?;
    // on colle tout dans un seul envoi, c'est plus rapide que trois petits
    let mut frame_bytes = vec![message_type as u8];
    frame_bytes.extend(length.to_be_bytes());
    frame_bytes.extend(payload);
    writer.write_all(&frame_bytes)?;
    writer.flush()
}

#[cfg(test)]
mod tests {
    use super::{FrameError, MAX_PAYLOAD_LENGTH, MessageType, read_frame, write_frame};

    #[test]
    fn only_the_thirteen_types_of_k3_exist() {
        for byte in 0..=255_u8 {
            let found = MessageType::from_byte(byte).map(|message_type| message_type as u8);
            let expected = (0x11..=0x1D).contains(&byte).then_some(byte);
            assert_eq!(found, expected);
        }
    }

    #[test]
    fn a_written_frame_is_read_back() {
        let mut bytes = Vec::new();
        write_frame(&mut bytes, MessageType::Rand, b"{}").unwrap();
        assert_eq!(bytes, [0x1A, 0, 0, 0, 2, b'{', b'}']);

        let frame = read_frame(&mut bytes.as_slice()).unwrap().unwrap();
        assert_eq!(frame.message_type, MessageType::Rand);
        assert_eq!(frame.payload, b"{}");
    }

    #[test]
    fn a_payload_too_long_is_refused_before_reading_it() {
        let mut bytes = vec![0x13];
        bytes.extend((MAX_PAYLOAD_LENGTH + 1).to_be_bytes());
        // y a rien après la longueur : vérifiée trop tard, on aurait `ConnectionCut`
        let result = read_frame(&mut bytes.as_slice());
        assert_eq!(result, Err(FrameError::BadFrame));
    }

    #[test]
    fn a_cut_is_not_a_normal_end() {
        let complete = [0x1A, 0, 0, 0, 2, b'{', b'}'];
        assert_eq!(read_frame(&mut &complete[..0]), Ok(None));
        for end in 1..complete.len() {
            let result = read_frame(&mut &complete[..end]);
            assert_eq!(result, Err(FrameError::ConnectionCut));
        }
    }
}
