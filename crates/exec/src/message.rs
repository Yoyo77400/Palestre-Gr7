//! Les messages en JSON, un type par message (K.3)
//!
//! `SUBMIT` n'est pas ici : son contenu est le fichier `.pbc` tel quel.

use serde::{Deserialize, Serialize};
use vm::Fault;

/// Ce que notre serveur annonce à tout le monde.
///
/// La version de la spécification est écrite ici et nulle part ailleurs (H.2).
pub const READY: Ready = Ready {
    proto: 1,
    spec: "PBC1",
    spec_version: "1.9.0",
    sessions_max: 16,
};

// --- ce que le client envoie ---

/// `OPEN` : le client se présente. Son nom est optionnel, on l'ignore.
#[derive(Debug, Deserialize)]
pub struct Open {
    /// La version du protocole qu'il parle.
    pub proto: i64,
}

/// `EXEC` : le client demande une exécution.
#[derive(Debug, Deserialize)]
pub struct Exec {
    /// Le programme à lancer.
    pub session: String,
    /// La mémoire de départ : il en faut 256, à vérifier après.
    pub mem: Vec<i64>,
    /// Le gaz. En `i64` exprès : 70000 doit donner `bad_budget`, pas `bad_frame`.
    pub budget: i64,
}

/// `SENSED` : la réponse à `SENSE`, une valeur ou une faute.
#[derive(Debug, Deserialize)]
pub struct Sensed {
    value: Option<i64>,
    fault: Option<String>,
}

impl Sensed {
    /// La réponse du capteur, ou `None` si le message ne veut rien dire.
    ///
    /// Il faut une valeur ou une faute, jamais les deux (K.3).
    #[must_use]
    pub fn answer(&self) -> Option<Result<i64, Fault>> {
        match (self.value, &self.fault) {
            (Some(value), None) => Some(Ok(value)),
            // `from_name` connaît pas BadHeader, donc il est refusé tout seul
            (None, Some(name)) => Fault::from_name(name).map(Err),
            _ => None,
        }
    }
}

/// `ACTED` : la réponse à `ACT`.
#[derive(Debug, Deserialize)]
pub struct Acted {
    /// Est-ce que l'action a marché ?
    pub ok: bool,
}

/// `DREW` : la réponse à `RAND`.
#[derive(Debug, Deserialize)]
pub struct Drew {
    /// La valeur tirée.
    pub value: i64,
}

// --- ce que le serveur envoie ---

/// `READY` : la réponse à `OPEN`.
#[derive(Debug, Serialize)]
pub struct Ready {
    /// La version du protocole.
    pub proto: i64,
    /// Le nom du format de bytecode.
    pub spec: &'static str,
    /// La version de la spécification.
    pub spec_version: &'static str,
    /// Le nombre de programmes qu'un client peut déposer.
    pub sessions_max: usize,
}

/// `SESSION` : la réponse à `SUBMIT`.
#[derive(Debug, Serialize)]
pub struct Session {
    /// Le numéro à redonner dans `EXEC`.
    pub session: String,
    /// L'empreinte du `.pbc` reçu, pour que le client vérifie.
    pub pbc_sha256: String,
    /// La taille du code.
    pub code_len: usize,
}

/// `SENSE` : que dit le capteur `k` ?
#[derive(Debug, Serialize)]
pub struct Sense {
    /// Le numéro du capteur.
    pub k: u8,
}

/// `ACT` : fais cette action.
#[derive(Debug, Serialize)]
pub struct Act {
    /// Le nom de l'action.
    pub kind: &'static str,
    /// Son argument.
    pub arg: i64,
}

/// `RAND` : tire une valeur. Il n'y a rien à préciser, ça donne `{}`.
#[derive(Debug, Serialize)]
pub struct Rand {}

/// `RESULT` : tout ce que l'exécution a donné.
#[derive(Debug, Serialize)]
pub struct ResultMessage {
    /// Les 256 cellules à la fin.
    pub mem: Vec<i64>,
    /// Le gaz consommé.
    pub gas_used: u16,
    /// Le nom de la faute, s'il y en a une.
    pub fault: Option<&'static str>,
    /// L'action tentée, s'il y en a une.
    pub act: Option<AttemptedAct>,
    /// Les valeurs passées à `TRACE`.
    pub trace: Vec<i64>,
}

/// L'action tentée, telle qu'elle apparaît dans `RESULT`.
#[derive(Debug, Serialize)]
pub struct AttemptedAct {
    /// Le nom de l'action.
    pub kind: &'static str,
    /// Son argument.
    pub arg: i64,
    /// Est-ce qu'elle a marché ?
    pub ok: bool,
}

/// `ERROR` : ce qui n'a pas marché.
#[derive(Debug, Serialize)]
pub struct ErrorMessage {
    /// Un des codes de K.8.
    pub code: &'static str,
    /// Une phrase pour un humain.
    pub message: &'static str,
}

#[cfg(test)]
mod tests {
    use super::{AttemptedAct, Exec, ResultMessage, Sensed};
    use serde_json::{from_str, to_string};
    use vm::Fault;

    #[test]
    fn a_budget_too_big_is_still_readable() {
        // c'est un `bad_budget`, donc le message doit pouvoir se lire quand même
        let exec: Exec = from_str(r#"{"session":"1","mem":[0],"budget":70000}"#).unwrap();
        assert_eq!(exec.budget, 70_000);
    }

    #[test]
    fn sensed_is_a_value_or_a_fault_but_never_both() {
        let answer = |json| from_str::<Sensed>(json).unwrap().answer();
        let bad_sensor = Some(Err(Fault::BadSensor));
        assert_eq!(answer(r#"{"value":-1}"#), Some(Ok(-1)));
        assert_eq!(answer(r#"{"fault":"BadSensor"}"#), bad_sensor);
        assert_eq!(answer(r#"{"value":1,"fault":"BadSensor"}"#), None);
        assert_eq!(answer(r#"{"fault":"BadHeader"}"#), None);
    }

    #[test]
    fn a_result_is_written_like_in_k3() {
        let result = ResultMessage {
            mem: vec![0, 98],
            gas_used: 137,
            fault: None,
            act: Some(AttemptedAct {
                kind: "MOVE",
                arg: 0,
                ok: true,
            }),
            trace: vec![1, 7],
        };
        let expected = r#"{"mem":[0,98],"gas_used":137,"fault":null,"act":{"kind":"MOVE","arg":0,"ok":true},"trace":[1,7]}"#;
        assert_eq!(to_string(&result).unwrap(), expected);
    }
}
