//! La machine : le cycle d'exécution d'un tour (B.2)

use pbc::{Instruction as I, Program, decode_at};

use crate::call_stack::CallStack;
use crate::environment::{Environment, Unavailable};
use crate::fault::Fault;
use crate::gas;
use crate::memory::Memory;
use crate::stack::DataStack;
use crate::trace::Trace;

/// Ce qu'un tour a produit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Outcome {
    /// Le gaz consommé : celui des instructions exécutées, y compris celle
    /// qui a levé la faute, jamais celui d'une instruction refusée (B.2).
    pub gas_used: u16,
    /// La faute qui a interrompu le tour, ou `None` s'il a fini sur `HALT`.
    pub fault: Option<Fault>,
}

/// Ce que le cycle fait après une instruction exécutée sans faute.
enum Flow {
    /// Passer à l'instruction qui suit.
    Next,
    /// Finir le tour.
    Halt,
}

/// La machine qui exécute les tours d'un agent.
///
/// Elle possède ce qui est remis à zéro à chaque tour : les deux piles et la
/// trace. La mémoire, qui survit au tour, lui est prêtée par l'appelant.
#[derive(Debug)]
pub struct Machine {
    gas_budget: u16,
    stack: DataStack,
    calls: CallStack,
    trace: Trace,
}

impl Machine {
    /// Une machine dont chaque tour dispose de `gas_budget` unités de gaz.
    ///
    /// La trace est réservée ici pour ce budget : c'est la seule allocation,
    /// et aucun tour n'en fera d'autre (D-010).
    #[must_use]
    pub fn new(gas_budget: u16) -> Self {
        Self {
            gas_budget,
            stack: DataStack::new(),
            calls: CallStack::new(),
            trace: Trace::for_budget(gas_budget),
        }
    }

    /// Exécute un tour de `program`, jusqu'à `HALT` ou jusqu'à une faute.
    ///
    /// Le tour repart de zéro : piles et trace vidées, `pc = 0`, gaz plein
    /// (B.1). Après une faute, `memory` reste telle que le tour l'a laissée :
    /// l'annulation de E.2 est le travail de l'appelant.
    ///
    /// # Errors
    ///
    /// Rend [`Unavailable`] si l'environnement n'a pas répondu : le tour est
    /// abandonné sans résultat (K.6). Une faute du programme n'est pas une
    /// erreur : elle est dans l'[`Outcome`].
    ///
    /// # Examples
    ///
    /// ```
    /// use vm::{Fault, Machine, Memory, Outcome};
    /// # use vm::{Action, Environment, Unavailable};
    /// # struct Nobody;
    /// # impl Environment for Nobody {
    /// #     fn sense(&mut self, _: u8) -> Result<Result<i64, Fault>, Unavailable> { Err(Unavailable) }
    /// #     fn act(&mut self, _: Action, _: i64) -> Result<bool, Unavailable> { Err(Unavailable) }
    /// #     fn rand(&mut self) -> Result<i64, Unavailable> { Err(Unavailable) }
    /// # }
    ///
    /// // Un programme d'un octet : `HALT`.
    /// let program = pbc::Program::load(b"PBC1\x01\x00\x00\x00\x00\x00\x00\x01\x00").unwrap();
    /// let mut memory = Memory::new();
    /// let mut machine = Machine::new(1000);
    ///
    /// let outcome = machine.run(&program, &mut memory, &mut Nobody);
    /// assert_eq!(outcome, Ok(Outcome { gas_used: 0, fault: None }));
    /// ```
    pub fn run<E: Environment>(
        &mut self,
        program: &Program,
        _memory: &mut Memory,
        _env: &mut E,
    ) -> Result<Outcome, Unavailable> {
        self.stack.clear();
        self.calls.clear();
        self.trace.clear();
        let code = program.code();
        let mut pc: usize = 0;
        let mut gas_left = self.gas_budget;

        let fault = loop {
            // Étapes 1 à 3 : lire l'instruction à `pc`.
            let instruction = match decode_at(code, pc) {
                Ok(instruction) => instruction,
                Err(error) => break Some(Fault::from(error)),
            };
            // Étape 4 : prélever le gaz, avant d'exécuter.
            gas_left = match gas_left.checked_sub(gas::cost(instruction)) {
                Some(rest) => rest,
                None => break Some(Fault::OutOfGas),
            };
            // Étapes 5 et 6 : exécuter, puis avancer.
            match self.execute(instruction, program) {
                Ok(Flow::Next) => pc = pc.wrapping_add(instruction.size()),
                Ok(Flow::Halt) => break None,
                Err(fault) => break Some(fault),
            }
        };

        Ok(Outcome {
            gas_used: self.gas_budget.wrapping_sub(gas_left),
            fault,
        })
    }

    /// Les valeurs passées à `TRACE` pendant le dernier tour, dans l'ordre.
    ///
    /// Une faute ne les efface pas (E.2) ; le tour suivant, si.
    #[must_use]
    pub fn trace(&self) -> &[i64] {
        self.trace.values()
    }

    /// Étape 5 de B.2 : l'effet d'une instruction dont le gaz est déjà payé.
    ///
    /// Les noms `a`, `b`, `c` sont ceux de la colonne « Pile » de B.3 : le
    /// dernier nommé est au sommet, donc dépilé le premier.
    fn execute(&mut self, instruction: I, program: &Program) -> Result<Flow, Fault> {
        match instruction {
            I::Halt => return Ok(Flow::Halt),
            I::JumpDest => {}
            I::PushC(k) => {
                let value = constant(program.constants(), i64::from(k))?;
                self.stack.push(value)?;
            }
            I::PushI(n) => self.stack.push(i64::from(n))?,
            I::Pop => {
                self.stack.pop()?;
            }
            I::Dup => {
                let a = self.stack.pop()?;
                self.stack.push(a)?;
                self.stack.push(a)?;
            }
            I::Swap => {
                let b = self.stack.pop()?;
                let a = self.stack.pop()?;
                self.stack.push(b)?;
                self.stack.push(a)?;
            }
            I::Over => {
                let b = self.stack.pop()?;
                let a = self.stack.pop()?;
                self.stack.push(a)?;
                self.stack.push(b)?;
                self.stack.push(a)?;
            }
            I::Rot => {
                let c = self.stack.pop()?;
                let b = self.stack.pop()?;
                let a = self.stack.pop()?;
                self.stack.push(b)?;
                self.stack.push(c)?;
                self.stack.push(a)?;
            }
            I::PushCx => {
                let k = self.stack.pop()?;
                let value = constant(program.constants(), k)?;
                self.stack.push(value)?;
            }
            I::Trace => {
                let value = self.stack.pop()?;
                self.trace.push(value);
            }
            // PROVISOIRE : les 32 instructions des blocs B8 à B16. Cette
            // branche disparaît quand le `match` est complet.
            _ => return Err(Fault::BadOpcode),
        }
        Ok(Flow::Next)
    }
}

/// La constante d'index `k`, pour `CONST` et `CONSTX`.
///
/// L'index reste un `i64` jusqu'ici : un `k` dépilé négatif ou trop grand
/// est refusé par le même test, sans jamais être tronqué.
fn constant(constants: &[i64], k: i64) -> Result<i64, Fault> {
    match usize::try_from(k) {
        Ok(index) => match constants.get(index) {
            Some(value) => Ok(*value),
            None => Err(Fault::BadConst),
        },
        Err(_) => Err(Fault::BadConst),
    }
}

#[cfg(test)]
mod tests {
    use super::{Machine, Outcome};
    use crate::environment::{Action, Environment, Unavailable};
    use crate::fault::Fault;
    use crate::memory::Memory;
    use pbc::Program;

    /// Un environnement qui ne répond jamais.
    struct Nobody;

    impl Environment for Nobody {
        fn sense(&mut self, _sensor: u8) -> Result<Result<i64, Fault>, Unavailable> {
            Err(Unavailable)
        }
        fn act(&mut self, _action: Action, _arg: i64) -> Result<bool, Unavailable> {
            Err(Unavailable)
        }
        fn rand(&mut self) -> Result<i64, Unavailable> {
            Err(Unavailable)
        }
    }

    /// Un tour de `code` sous `gas_budget`, sur une machine et une mémoire
    /// neuves : ce qu'il a produit, et sa trace.
    fn turn(constants: &[i64], code: &[u8], gas_budget: u16) -> (Outcome, Vec<i64>) {
        let mut file = b"PBC1\x01\x00".to_vec();
        file.extend(u16::try_from(constants.len()).unwrap().to_be_bytes());
        for constant in constants {
            file.extend(constant.to_be_bytes());
        }
        file.extend(u32::try_from(code.len()).unwrap().to_be_bytes());
        file.extend(code);
        let program = Program::load(&file).unwrap();
        let mut machine = Machine::new(gas_budget);
        let outcome = machine
            .run(&program, &mut Memory::new(), &mut Nobody)
            .unwrap();
        (outcome, machine.trace().to_vec())
    }

    /// Le même tour, sans constantes, quand la trace n'importe pas.
    fn run(code: &[u8], gas_budget: u16) -> Outcome {
        turn(&[], code, gas_budget).0
    }

    /// La trace d'un tour sans constantes qui finit sur `HALT`.
    fn traced(code: &[u8]) -> Vec<i64> {
        let (outcome, trace) = turn(&[], code, 1000);
        assert_eq!(outcome.fault, None);
        trace
    }

    const HALT: u8 = 0x00;
    const CONST: u8 = 0x01;
    const PUSHI16: u8 = 0x02;
    const DROP: u8 = 0x03;
    const DUP: u8 = 0x04;
    const SWAP: u8 = 0x05;
    const OVER: u8 = 0x06;
    const ROT: u8 = 0x07;
    const CONSTX: u8 = 0x08;
    const JUMPDEST: u8 = 0x43;
    const TRACE: u8 = 0xF0;

    /// `PUSHI16 1`, `PUSHI16 2`, `PUSHI16 3` : la pile `1 2 3`, 3 au sommet.
    const ONE_TWO_THREE: [u8; 9] = [PUSHI16, 0, 1, PUSHI16, 0, 2, PUSHI16, 0, 3];

    #[test]
    fn halt_ends_the_turn_and_costs_nothing() {
        let outcome = run(&[HALT], 1000);
        assert_eq!(outcome.fault, None);
        assert_eq!(outcome.gas_used, 0);
    }

    #[test]
    fn each_executed_instruction_is_charged_and_pc_advances() {
        let outcome = run(&[JUMPDEST, JUMPDEST, JUMPDEST, HALT], 1000);
        assert_eq!(outcome.fault, None);
        assert_eq!(outcome.gas_used, 3);
    }

    #[test]
    fn a_decode_fault_ends_the_turn_and_takes_no_gas() {
        // Sans `HALT`, `pc` sort du code.
        let walked_off = run(&[JUMPDEST, JUMPDEST], 1000);
        assert_eq!(walked_off.fault, Some(Fault::PcOutOfRange));
        assert_eq!(walked_off.gas_used, 2);

        let unknown = run(&[JUMPDEST, 0x99], 1000);
        assert_eq!(unknown.fault, Some(Fault::BadOpcode));
        assert_eq!(unknown.gas_used, 1);

        // `PUSHI16` sans ses deux octets d'opérande.
        let cut = run(&[JUMPDEST, 0x02, 0x00], 1000);
        assert_eq!(cut.fault, Some(Fault::Truncated));
        assert_eq!(cut.gas_used, 1);
    }

    #[test]
    fn a_refused_instruction_is_not_charged() {
        // `CONSTX` coûte 2 : il reste 1 après le `JUMPDEST`.
        let outcome = run(&[JUMPDEST, CONSTX, HALT], 2);
        assert_eq!(outcome.fault, Some(Fault::OutOfGas));
        assert_eq!(outcome.gas_used, 1);
    }

    #[test]
    fn gas_running_out_exactly_faults_on_the_next_instruction() {
        let outcome = run(&[JUMPDEST, JUMPDEST, JUMPDEST, HALT], 2);
        assert_eq!(outcome.fault, Some(Fault::OutOfGas));
        assert_eq!(outcome.gas_used, 2);
    }

    #[test]
    fn halt_is_never_refused_even_with_no_gas_left() {
        let outcome = run(&[JUMPDEST, HALT], 1);
        assert_eq!(outcome.fault, None);
        assert_eq!(outcome.gas_used, 1);
    }

    #[test]
    fn every_turn_starts_again_with_the_full_budget() {
        let program = Program::load(b"PBC1\x01\x00\x00\x00\x00\x00\x00\x02\x43\x00").unwrap();
        let mut machine = Machine::new(1);
        let mut memory = Memory::new();
        let first = machine.run(&program, &mut memory, &mut Nobody);
        let second = machine.run(&program, &mut memory, &mut Nobody);
        assert_eq!(first, second);
        assert_eq!(first.unwrap().gas_used, 1);
    }

    #[test]
    fn pushi16_extends_the_sign_of_its_operand() {
        assert_eq!(traced(&[PUSHI16, 0xFF, 0xFE, TRACE, HALT]), [-2]);
        assert_eq!(traced(&[PUSHI16, 0x7F, 0xFF, TRACE, HALT]), [32_767]);
    }

    #[test]
    fn drop_removes_the_top() {
        let code = [&ONE_TWO_THREE[..], &[DROP, TRACE, TRACE, HALT]].concat();
        assert_eq!(traced(&code), [2, 1]);
    }

    #[test]
    fn dup_copies_the_top() {
        let code = [&ONE_TWO_THREE[..], &[DUP, TRACE, TRACE, TRACE, TRACE, HALT]].concat();
        assert_eq!(traced(&code), [3, 3, 2, 1]);
    }

    #[test]
    fn swap_exchanges_the_two_top_values() {
        let code = [&ONE_TWO_THREE[..], &[SWAP, TRACE, TRACE, TRACE, HALT]].concat();
        assert_eq!(traced(&code), [2, 3, 1]);
    }

    #[test]
    fn over_copies_the_second_value_on_top() {
        let code = [
            &ONE_TWO_THREE[..],
            &[OVER, TRACE, TRACE, TRACE, TRACE, HALT],
        ]
        .concat();
        assert_eq!(traced(&code), [2, 3, 2, 1]);
    }

    #[test]
    fn rot_brings_the_third_value_on_top() {
        // `a b c -- b c a` : on dépile `a`, puis `c`, puis `b`.
        let code = [&ONE_TWO_THREE[..], &[ROT, TRACE, TRACE, TRACE, HALT]].concat();
        assert_eq!(traced(&code), [1, 3, 2]);
    }

    #[test]
    fn const_reads_the_table_and_faults_outside_it() {
        let (outcome, trace) = turn(&[7, -9], &[CONST, 0, 1, TRACE, HALT], 1000);
        assert_eq!((outcome.fault, trace), (None, vec![-9]));

        let (outcome, _) = turn(&[7, -9], &[CONST, 0, 2, HALT], 1000);
        assert_eq!(outcome.fault, Some(Fault::BadConst));
        assert_eq!(outcome.gas_used, 1);
    }

    #[test]
    fn constx_pops_its_index_and_never_truncates_it() {
        let (outcome, trace) = turn(&[7, -9], &[PUSHI16, 0, 1, CONSTX, TRACE, HALT], 1000);
        assert_eq!((outcome.fault, trace), (None, vec![-9]));

        let negative = turn(&[7, -9], &[PUSHI16, 0xFF, 0xFF, CONSTX, HALT], 1000).0;
        assert_eq!(negative.fault, Some(Fault::BadConst));

        let past_the_end = turn(&[7, -9], &[PUSHI16, 0, 2, CONSTX, HALT], 1000).0;
        assert_eq!(past_the_end.fault, Some(Fault::BadConst));
    }

    #[test]
    fn an_instruction_short_of_values_underflows_and_has_paid() {
        let one = [PUSHI16, 0, 1];
        let two = [PUSHI16, 0, 1, PUSHI16, 0, 2];
        let cases: [(&[u8], u8, u16); 7] = [
            (&[], DROP, 1),
            (&[], DUP, 1),
            (&[], TRACE, 1),
            (&[], CONSTX, 2),
            (&one, SWAP, 2),
            (&one, OVER, 2),
            (&two, ROT, 3),
        ];
        for (before, opcode, gas_used) in cases {
            let outcome = run(&[before, &[opcode, HALT]].concat(), 1000);
            assert_eq!(outcome.fault, Some(Fault::StackUnderflow), "{opcode:#04x}");
            assert_eq!(outcome.gas_used, gas_used, "{opcode:#04x}");
        }
    }

    #[test]
    fn dup_and_over_on_a_full_stack_overflow() {
        let full = [PUSHI16, 0, 1].repeat(64);
        for opcode in [DUP, OVER] {
            let outcome = run(&[&full[..], &[opcode, HALT]].concat(), 1000);
            assert_eq!(outcome.fault, Some(Fault::StackOverflow), "{opcode:#04x}");
            assert_eq!(outcome.gas_used, 65, "{opcode:#04x}");
        }
    }

    #[test]
    fn the_trace_survives_a_fault_and_not_the_next_turn() {
        let (outcome, trace) = turn(&[], &[PUSHI16, 0, 5, TRACE, DROP], 1000);
        assert_eq!(outcome.fault, Some(Fault::StackUnderflow));
        assert_eq!(trace, [5]);

        // `PUSHI16 5`, `TRACE`, `HALT`, deux tours de suite sur la même machine.
        let program =
            Program::load(b"PBC1\x01\x00\x00\x00\x00\x00\x00\x05\x02\x00\x05\xF0\x00").unwrap();
        let mut machine = Machine::new(1000);
        let mut memory = Memory::new();
        for _ in 0..2 {
            machine.run(&program, &mut memory, &mut Nobody).unwrap();
            assert_eq!(machine.trace(), [5]);
        }
    }
}
