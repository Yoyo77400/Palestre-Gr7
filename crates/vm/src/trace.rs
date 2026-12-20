//! La trace d'un tour : les valeurs passées à `TRACE` (B.3)

/// Les valeurs qu'un programme a passées à `TRACE` pendant un tour, dans
/// l'ordre.
///
/// `TRACE` coûte 1 unité de gaz : un tour de budget `b` produit au plus `b`
/// entrées (B.3). Toute la place est donc réservée à la création, et ajouter
/// une entrée pendant le tour n'alloue pas.
#[derive(Debug)]
pub struct Trace {
    values: Vec<i64>,
}

impl Trace {
    /// Une trace vide, avec la place pour un tour de `gas_budget` unités.
    ///
    /// C'est la seule allocation : elle a lieu avant le tour, une fois.
    #[must_use]
    pub fn for_budget(gas_budget: u16) -> Self {
        Self {
            values: Vec::with_capacity(usize::from(gas_budget)),
        }
    }

    /// Ajoute `value` à la fin de la trace.
    pub fn push(&mut self, value: i64) {
        self.values.push(value);
    }

    /// Les valeurs tracées, de la première à la dernière.
    #[must_use]
    pub fn values(&self) -> &[i64] {
        &self.values
    }

    /// Vide la trace pour le tour suivant, en gardant la place réservée.
    pub fn clear(&mut self) {
        self.values.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::Trace;

    #[test]
    fn values_come_out_in_the_order_they_were_traced() {
        let mut trace = Trace::for_budget(1000);
        assert!(trace.values().is_empty());
        trace.push(7);
        trace.push(-1);
        assert_eq!(trace.values(), [7, -1]);
    }

    #[test]
    fn a_full_budget_of_entries_never_reallocates() {
        // Le pire cas de B.3 : le budget maximal, dépensé entièrement en `TRACE`.
        let mut trace = Trace::for_budget(u16::MAX);
        let buffer = trace.values.as_ptr();
        for value in 0..i64::from(u16::MAX) {
            trace.push(value);
        }
        assert_eq!(trace.values().len(), 65_535);
        // Même adresse : le tampon n'a pas été réalloué.
        assert_eq!(trace.values.as_ptr(), buffer);
    }

    #[test]
    fn clear_empties_the_trace_and_keeps_its_room() {
        let mut trace = Trace::for_budget(10);
        let buffer = trace.values.as_ptr();
        for value in 0..10 {
            trace.push(value);
        }
        trace.clear();
        assert!(trace.values().is_empty());
        for value in 0..10 {
            trace.push(value);
        }
        assert_eq!(trace.values.as_ptr(), buffer);
    }
}
