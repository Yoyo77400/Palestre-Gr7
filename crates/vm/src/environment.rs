//! Ce que la machine demande au monde extérieur : `SENSE`, `ACT` et `RAND`

use crate::fault::Fault;

/// Une action de `ACT` (E.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `0` — se déplacer d'une case.
    Move,
    /// `1` — ramasser la ressource de la case.
    Take,
    /// `2` — déposer de la ressource sur la case.
    Drop,
    /// `3` — convertir de la ressource portée en énergie.
    Eat,
}

impl Action {
    /// L'action de numéro `k`, ou `None` si `k` est hors de `0..=3`.
    ///
    /// Un `None` devient `Fault::BadAction` dans la machine : aucune action
    /// inconnue n'est transmise à l'environnement (E.4).
    #[must_use]
    pub const fn from_code(k: u8) -> Option<Self> {
        match k {
            0 => Some(Self::Move),
            1 => Some(Self::Take),
            2 => Some(Self::Drop),
            3 => Some(Self::Eat),
            _ => None,
        }
    }

    /// Le nom de l'action, tel qu'il s'écrit dans un message (K.3).
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Move => "MOVE",
            Self::Take => "TAKE",
            Self::Drop => "DROP",
            Self::Eat => "EAT",
        }
    }
}

/// L'action tentée pendant un tour, réussie ou pas (K.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Attempt {
    /// Ce que le robot a voulu faire.
    pub action: Action,
    /// L'argument donné à `ACT`.
    pub arg: i64,
    /// Est-ce que ça a marché ?
    pub ok: bool,
}

/// L'environnement n'a pas pu répondre.
///
/// Le tour est alors abandonné sans résultat : ce n'est pas une faute du
/// programme (K.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable;

/// Le monde vu par la machine.
///
/// La machine ne connaît ni grille, ni adversaire, ni hasard : elle pose ses
/// questions ici (K.1). L'arène y répond avec son plateau, l'exécuteur en
/// interrogeant le client, un test avec des réponses écrites d'avance.
///
/// # Examples
///
/// ```
/// use vm::{Action, Environment, Fault, Unavailable};
///
/// /// Un monde où seul le capteur 6 existe et où toute action échoue.
/// struct Alone;
///
/// impl Environment for Alone {
///     fn sense(&mut self, sensor: u8) -> Result<Result<i64, Fault>, Unavailable> {
///         match sensor {
///             6 => Ok(Ok(1)),
///             _ => Ok(Err(Fault::BadSensor)),
///         }
///     }
///     fn act(&mut self, _action: Action, _arg: i64) -> Result<bool, Unavailable> {
///         Ok(false)
///     }
///     fn rand(&mut self) -> Result<i64, Unavailable> {
///         Ok(4)
///     }
/// }
///
/// let mut world = Alone;
/// assert_eq!(world.sense(6), Ok(Ok(1)));
/// assert_eq!(world.sense(200), Ok(Err(Fault::BadSensor)));
/// ```
pub trait Environment {
    /// `SENSE k` : la valeur du capteur `sensor`.
    ///
    /// Trois issues : `Ok(Ok(v))`, la valeur à empiler ; `Ok(Err(fault))`, la
    /// faute que la machine doit lever, `BadSensor` pour un capteur inconnu ;
    /// `Err(Unavailable)`, aucune réponse.
    ///
    /// # Errors
    ///
    /// Rend [`Unavailable`] si l'environnement n'a pas pu répondre.
    fn sense(&mut self, sensor: u8) -> Result<Result<i64, Fault>, Unavailable>;

    /// `ACT k` : tente `action` avec l'argument `arg`, et dit si elle a réussi.
    ///
    /// Un échec (`Ok(false)`) n'est pas une faute : le tour continue (E.4).
    ///
    /// # Errors
    ///
    /// Rend [`Unavailable`] si l'environnement n'a pas pu répondre.
    fn act(&mut self, action: Action, arg: i64) -> Result<bool, Unavailable>;

    /// `RAND` : une valeur tirée par l'environnement, jamais par la machine.
    ///
    /// # Errors
    ///
    /// Rend [`Unavailable`] si l'environnement n'a pas pu répondre.
    fn rand(&mut self) -> Result<i64, Unavailable>;
}

#[cfg(test)]
mod tests {
    use super::Action;

    #[test]
    fn the_four_actions_have_the_codes_of_e4() {
        assert_eq!(Action::from_code(0), Some(Action::Move));
        assert_eq!(Action::from_code(1), Some(Action::Take));
        assert_eq!(Action::from_code(2), Some(Action::Drop));
        assert_eq!(Action::from_code(3), Some(Action::Eat));
    }

    #[test]
    fn the_four_actions_have_the_names_of_k3() {
        let names = [0, 1, 2, 3].map(|k| Action::from_code(k).unwrap().name());
        assert_eq!(names, ["MOVE", "TAKE", "DROP", "EAT"]);
    }

    #[test]
    fn every_other_code_is_no_action() {
        for k in 4..=255_u8 {
            assert_eq!(Action::from_code(k), None);
        }
    }
}
