//! La machine : le cycle d'exécution d'un tour (B.2)

use pbc::{Instruction as I, Program, decode_at};

use crate::call_stack::CallStack;
use crate::environment::{Action, Attempt, Environment, Unavailable};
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
    /// Sauter à `target`.
    Jump(usize),
}

/// Ce qui arrête un tour avant `HALT`.
///
/// Les deux se propagent par `?` dans `execute`, et `run` les sépare : une
/// faute va dans l'[`Outcome`], un environnement muet abandonne le tour.
enum Interrupt {
    /// Le programme a fauté (B.5).
    Fault(Fault),
    /// L'environnement n'a pas répondu (K.6).
    Unavailable,
}

impl From<Fault> for Interrupt {
    fn from(fault: Fault) -> Self {
        Self::Fault(fault)
    }
}

impl From<Unavailable> for Interrupt {
    fn from(_: Unavailable) -> Self {
        Self::Unavailable
    }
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
    /// L'action déjà tentée pendant ce tour, s'il y en a une.
    act: Option<Attempt>,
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
            act: None,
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
        memory: &mut Memory,
        env: &mut E,
    ) -> Result<Outcome, Unavailable> {
        self.stack.clear();
        self.calls.clear();
        self.trace.clear();
        self.act = None;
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
            let next = pc.wrapping_add(instruction.size());
            match self.execute(instruction, program, memory, env, gas_left, next) {
                Ok(Flow::Next) => pc = next,
                Ok(Flow::Jump(target)) => pc = target,
                Ok(Flow::Halt) => break None,
                Err(Interrupt::Fault(fault)) => break Some(fault),
                Err(Interrupt::Unavailable) => return Err(Unavailable),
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

    /// L'action tentée pendant le dernier tour, ou `None`.
    ///
    /// Comme la trace, une faute ne l'efface pas (E.2).
    #[must_use]
    pub fn act(&self) -> Option<Attempt> {
        self.act
    }

    /// Étape 5 de B.2 : l'effet d'une instruction dont le gaz est déjà payé.
    ///
    /// Les noms `a`, `b`, `c` sont ceux de la colonne « Pile » de B.3 : le
    /// dernier nommé est au sommet, donc dépilé le premier.
    ///
    /// `gas_left` est le gaz qui reste une fois cette instruction payée :
    /// c'est la valeur que `GAS` empile (B.7).
    fn execute<E: Environment>(
        &mut self,
        instruction: I,
        program: &Program,
        memory: &mut Memory,
        env: &mut E,
        gas_left: u16,
        next: usize,
    ) -> Result<Flow, Interrupt> {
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
            I::Add => {
                let b = self.stack.pop()?;
                let a = self.stack.pop()?;
                self.stack.push(a.wrapping_add(b))?;
            }
            I::Sub => {
                let b = self.stack.pop()?;
                let a = self.stack.pop()?;
                self.stack.push(a.wrapping_sub(b))?;
            }
            I::Mul => {
                let b = self.stack.pop()?;
                let a = self.stack.pop()?;
                self.stack.push(a.wrapping_mul(b))?;
            }
            I::Div => {
                let b = self.stack.pop()?;
                let a = self.stack.pop()?;
                if b == 0 {
                    return Err(Fault::DivByZero.into());
                }
                // `b` n'est pas nul : `None` ne peut plus être que
                // `i64::MIN / -1`, qui enveloppé vaut `i64::MIN`.
                self.stack.push(a.checked_div(b).unwrap_or(i64::MIN))?;
            }
            I::Mod => {
                let b = self.stack.pop()?;
                let a = self.stack.pop()?;
                if b == 0 {
                    return Err(Fault::DivByZero.into());
                }
                // Le reste a le signe de `a`. `None` ne peut plus être que
                // `i64::MIN % -1`, qui vaut `0`.
                self.stack.push(a.checked_rem(b).unwrap_or(0))?;
            }
            I::Neg => {
                let a = self.stack.pop()?;
                self.stack.push(a.wrapping_neg())?;
            }
            I::Eq => {
                let b = self.stack.pop()?;
                let a = self.stack.pop()?;
                self.stack.push(i64::from(a == b))?;
            }
            I::Lt => {
                let b = self.stack.pop()?;
                let a = self.stack.pop()?;
                self.stack.push(i64::from(a < b))?;
            }
            I::Gt => {
                let b = self.stack.pop()?;
                let a = self.stack.pop()?;
                self.stack.push(i64::from(a > b))?;
            }
            I::Not => {
                let a = self.stack.pop()?;
                self.stack.push(i64::from(a == 0))?;
            }
            I::BNot => {
                let a = self.stack.pop()?;
                self.stack.push(!a)?;
            }
            I::And => {
                let b = self.stack.pop()?;
                let a = self.stack.pop()?;
                self.stack.push(a & b)?;
            }
            I::Or => {
                let b = self.stack.pop()?;
                let a = self.stack.pop()?;
                self.stack.push(a | b)?;
            }
            I::Xor => {
                let b = self.stack.pop()?;
                let a = self.stack.pop()?;
                self.stack.push(a ^ b)?;
            }
            I::Shl => {
                let n = self.stack.pop()?;
                let a = self.stack.pop()?;
                let v = match n {
                    0..=63 => ((a as u64) << n) as i64,
                    _ => 0,
                };
                self.stack.push(v)?;
            }
            I::Shr => {
                let n = self.stack.pop()?;
                let a = self.stack.pop()?;
                let v = match n {
                    0..=63 => ((a as u64) >> n) as i64,
                    _ => 0,
                };
                self.stack.push(v)?;
            }
            I::Sar => {
                let n = self.stack.pop()?;
                let a = self.stack.pop()?;
                let v = match n {
                    0..=63 => a >> n,
                    _ => a >> 63,
                };
                self.stack.push(v)?;
            }
            I::Jmp(d) => {
                let target = next.checked_add_signed(isize::from(d));
                return Ok(Flow::Jump(landing(program.code(), target)?));
            }
            I::Jz(d) => {
                let c = self.stack.pop()?;
                if c == 0 {
                    let target = next.checked_add_signed(isize::from(d));
                    return Ok(Flow::Jump(landing(program.code(), target)?));
                }
            }
            I::Jnz(d) => {
                let c = self.stack.pop()?;
                if c != 0 {
                    let target = next.checked_add_signed(isize::from(d));
                    return Ok(Flow::Jump(landing(program.code(), target)?));
                }
            }
            I::JmpX => {
                // ici la cible est absolue, du coup pas de calcul avec `next`
                let t = self.stack.pop()?;
                let target = usize::try_from(t).ok();
                return Ok(Flow::Jump(landing(program.code(), target)?));
            }
            I::Call(d) => {
                // on note où revenir avant de sauter, sinon on est perdu
                self.calls.push(next)?;
                let target = next.checked_add_signed(isize::from(d));
                return Ok(Flow::Jump(landing(program.code(), target)?));
            }
            I::CallX => {
                // on dépile la cible d'abord : si la pile est vide, on note rien
                let t = self.stack.pop()?;
                self.calls.push(next)?;
                let target = usize::try_from(t).ok();
                return Ok(Flow::Jump(landing(program.code(), target)?));
            }
            // pas de `landing` ici : au retour, pas besoin de JUMPDEST (B.4)
            I::Ret => return Ok(Flow::Jump(self.calls.pop()?)),
            I::LoadX => {
                let addr = self.stack.pop()?;
                self.stack.push(memory.load(addr)?)?;
            }
            I::StoreX => {
                let addr = self.stack.pop()?;
                let v = self.stack.pop()?;
                memory.store(addr, v)?;
            }
            I::Load(k) => self.stack.push(memory.load(i64::from(k))?)?,
            I::Store(k) => {
                let v = self.stack.pop()?;
                memory.store(i64::from(k), v)?;
            }
            I::Sense(k) => {
                let answer = env.sense(k)?;
                let v = answer?;
                self.stack.push(v)?;
            }
            I::Act(k) => {
                let arg = self.stack.pop()?;
                let action = Action::from_code(k).ok_or(Fault::BadAction)?;
                if self.act.is_some() {
                    return Err(Fault::AlreadyActed.into());
                }
                let ok = env.act(action, arg)?;
                // on garde tout : `palestre exec` doit le renvoyer dans RESULT
                self.act = Some(Attempt { action, arg, ok });
                self.stack.push(i64::from(ok))?;
            }
            I::Rand => {
                let v = env.rand()?;
                self.stack.push(v)?;
            }
            I::Gas => self.stack.push(i64::from(gas_left))?,
        }
        Ok(Flow::Next)
    }
}

/// L'adresse `target`, si on a le droit d'y sauter (B.4).
fn landing(code: &[u8], target: Option<usize>) -> Result<usize, Fault> {
    match target {
        Some(t) if code.get(t) == Some(&I::JumpDest.opcode()) => Ok(t),
        _ => Err(Fault::BadJump),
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
    use crate::environment::{Action, Attempt, Environment, Unavailable};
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

    /// Un environnement dont seul le hasard répond : `RAND` rend les valeurs
    /// de `draws` dans l'ordre, puis plus rien.
    struct Dice {
        draws: Vec<i64>,
        asked: usize,
    }

    impl Environment for Dice {
        fn sense(&mut self, _sensor: u8) -> Result<Result<i64, Fault>, Unavailable> {
            Err(Unavailable)
        }
        fn act(&mut self, _action: Action, _arg: i64) -> Result<bool, Unavailable> {
            Err(Unavailable)
        }
        fn rand(&mut self) -> Result<i64, Unavailable> {
            let draw = self.draws.get(self.asked).copied().ok_or(Unavailable);
            self.asked = self.asked.saturating_add(1);
            draw
        }
    }

    /// Un faux monde : murs au nord et à l'ouest, et toute action réussit.
    struct World;

    impl Environment for World {
        fn sense(&mut self, sensor: u8) -> Result<Result<i64, Fault>, Unavailable> {
            match sensor {
                8 => Ok(Ok(9)),
                _ => Ok(Err(Fault::BadSensor)),
            }
        }
        fn act(&mut self, _action: Action, _arg: i64) -> Result<bool, Unavailable> {
            Ok(true)
        }
        fn rand(&mut self) -> Result<i64, Unavailable> {
            Err(Unavailable)
        }
    }

    /// Le fichier `.pbc` de `constants` et `code`, chargé.
    fn program(constants: &[i64], code: &[u8]) -> Program {
        let mut file = b"PBC1\x01\x00".to_vec();
        file.extend(u16::try_from(constants.len()).unwrap().to_be_bytes());
        for constant in constants {
            file.extend(constant.to_be_bytes());
        }
        file.extend(u32::try_from(code.len()).unwrap().to_be_bytes());
        file.extend(code);
        Program::load(&file).unwrap()
    }

    /// Un tour de `code` sur `memory`, sous un budget de 1000 : ce qu'il a
    /// produit, et sa trace.
    fn turn_on(memory: &mut Memory, constants: &[i64], code: &[u8]) -> (Outcome, Vec<i64>) {
        let program = program(constants, code);
        let mut machine = Machine::new(1000);
        let outcome = machine.run(&program, memory, &mut Nobody).unwrap();
        (outcome, machine.trace().to_vec())
    }

    /// Un tour de `code` sous `gas_budget`, sur une machine et une mémoire
    /// neuves : ce qu'il a produit, et sa trace.
    fn turn(constants: &[i64], code: &[u8], gas_budget: u16) -> (Outcome, Vec<i64>) {
        let program = program(constants, code);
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
    const ADD: u8 = 0x10;
    const SUB: u8 = 0x11;
    const MUL: u8 = 0x12;
    const DIV: u8 = 0x13;
    const MOD: u8 = 0x14;
    const NEG: u8 = 0x15;
    const EQ: u8 = 0x20;
    const SENSE: u8 = 0x60;
    const LT: u8 = 0x21;
    const GT: u8 = 0x22;
    const NOT: u8 = 0x23;
    const AND: u8 = 0x24;
    const OR: u8 = 0x25;
    const XOR: u8 = 0x26;
    const SHL: u8 = 0x27;
    const SHR: u8 = 0x28;
    const BNOT: u8 = 0x29;
    const SAR: u8 = 0x2D;
    const LOADX: u8 = 0x30;
    const STOREX: u8 = 0x31;
    const LOAD: u8 = 0x32;
    const STORE: u8 = 0x33;
    const JMP: u8 = 0x40;
    const JZ: u8 = 0x41;
    const JNZ: u8 = 0x42;
    const JUMPDEST: u8 = 0x43;
    const JMPX: u8 = 0x44;
    const CALL: u8 = 0x50;
    const RETURN: u8 = 0x51;
    const CALLX: u8 = 0x52;
    const ACT: u8 = 0x61;
    const RAND: u8 = 0x70;
    const GAS: u8 = 0x71;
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

    /// La trace de `a b OP TRACE HALT`, `a` et `b` venant de la table de
    /// constantes pour pouvoir être n'importe quel `i64`.
    fn binary(a: i64, b: i64, opcode: u8) -> Vec<i64> {
        let code = [CONST, 0, 0, CONST, 0, 1, opcode, TRACE, HALT];
        let (outcome, trace) = turn(&[a, b], &code, 1000);
        assert_eq!(outcome.fault, None);
        trace
    }

    #[test]
    fn add_sub_and_mul_take_a_then_b() {
        assert_eq!(binary(7, 5, ADD), [12]);
        // `a b -- a-b` : `b` est au sommet, c'est lui qu'on retranche.
        assert_eq!(binary(7, 5, SUB), [2]);
        assert_eq!(binary(5, 7, SUB), [-2]);
        assert_eq!(binary(7, -5, MUL), [-35]);
    }

    #[test]
    fn an_overflow_wraps_and_is_never_a_fault() {
        assert_eq!(binary(i64::MAX, 1, ADD), [i64::MIN]);
        assert_eq!(binary(i64::MIN, 1, SUB), [i64::MAX]);
        assert_eq!(binary(i64::MAX, 2, MUL), [-2]);
        let code = [CONST, 0, 0, NEG, TRACE, HALT];
        assert_eq!(turn(&[i64::MIN], &code, 1000).1, [i64::MIN]);
    }

    #[test]
    fn div_truncates_toward_zero_and_mod_keeps_the_sign_of_a() {
        assert_eq!(binary(7, 2, DIV), [3]);
        assert_eq!(binary(-7, 2, DIV), [-3]);
        assert_eq!(binary(7, -2, DIV), [-3]);
        assert_eq!(binary(7, 2, MOD), [1]);
        assert_eq!(binary(-7, 2, MOD), [-1]);
        assert_eq!(binary(7, -2, MOD), [1]);
    }

    #[test]
    fn min_divided_by_minus_one_wraps() {
        assert_eq!(binary(i64::MIN, -1, DIV), [i64::MIN]);
        assert_eq!(binary(i64::MIN, -1, MOD), [0]);
    }

    #[test]
    fn neg_changes_the_sign() {
        assert_eq!(traced(&[PUSHI16, 0, 5, NEG, TRACE, HALT]), [-5]);
        assert_eq!(traced(&[PUSHI16, 0xFF, 0xFB, NEG, TRACE, HALT]), [5]);
    }

    #[test]
    fn dividing_by_zero_faults_and_has_paid() {
        for opcode in [DIV, MOD] {
            // Deux `PUSHI16` à 1, puis 7 pour `DIV` ou `MOD`.
            let outcome = run(&[PUSHI16, 0, 9, PUSHI16, 0, 0, opcode, HALT], 1000);
            assert_eq!(outcome.fault, Some(Fault::DivByZero), "{opcode:#04x}");
            assert_eq!(outcome.gas_used, 9, "{opcode:#04x}");
        }
    }

    #[test]
    fn a_missing_operand_underflows_before_the_zero_is_looked_at() {
        // Un seul `0` sur la pile : il manque `a`, ce n'est pas `DivByZero`.
        for opcode in [DIV, MOD] {
            let outcome = run(&[PUSHI16, 0, 0, opcode, HALT], 1000);
            assert_eq!(outcome.fault, Some(Fault::StackUnderflow), "{opcode:#04x}");
        }
        for opcode in [ADD, SUB, MUL] {
            let outcome = run(&[PUSHI16, 0, 1, opcode, HALT], 1000);
            assert_eq!(outcome.fault, Some(Fault::StackUnderflow), "{opcode:#04x}");
            assert_eq!(outcome.gas_used, 3, "{opcode:#04x}");
        }
        let outcome = run(&[NEG, HALT], 1000);
        assert_eq!(outcome.fault, Some(Fault::StackUnderflow));
        assert_eq!(outcome.gas_used, 2);
    }

    #[test]
    fn eq_lt_and_gt_answer_zero_or_one_and_compare_a_to_b() {
        assert_eq!(binary(4, 4, EQ), [1]);
        assert_eq!(binary(4, 5, EQ), [0]);
        // `a b -- a<b` : `a` est dessous, `b` au sommet.
        assert_eq!(binary(4, 5, LT), [1]);
        assert_eq!(binary(5, 4, LT), [0]);
        assert_eq!(binary(4, 4, LT), [0]);
        assert_eq!(binary(5, 4, GT), [1]);
        assert_eq!(binary(4, 5, GT), [0]);
        assert_eq!(binary(4, 4, GT), [0]);
    }

    #[test]
    fn lt_and_gt_are_signed() {
        // En non signé, `-1` serait le plus grand des entiers.
        assert_eq!(binary(-1, 1, LT), [1]);
        assert_eq!(binary(-1, 1, GT), [0]);
        assert_eq!(binary(i64::MIN, i64::MAX, LT), [1]);
    }

    #[test]
    fn not_is_logical_one_only_for_zero() {
        assert_eq!(traced(&[PUSHI16, 0, 0, NOT, TRACE, HALT]), [1]);
        assert_eq!(traced(&[PUSHI16, 0, 5, NOT, TRACE, HALT]), [0]);
        assert_eq!(traced(&[PUSHI16, 0xFF, 0xFF, NOT, TRACE, HALT]), [0]);
    }

    #[test]
    fn and_keeps_common_bits_and_or_merges_them() {
        assert_eq!(binary(12, 10, AND), [8]);
        assert_eq!(binary(12, 10, OR), [14]);
    }

    #[test]
    fn xor_keeps_the_bits_that_differ() {
        assert_eq!(binary(12, 10, XOR), [6]);
        assert_eq!(binary(12, 12, XOR), [0]);
    }

    #[test]
    fn bnot_flips_every_bit() {
        assert_eq!(traced(&[PUSHI16, 0, 0, BNOT, TRACE, HALT]), [-1]);
        assert_eq!(traced(&[PUSHI16, 0, 5, BNOT, TRACE, HALT]), [-6]);
    }

    #[test]
    fn shl_and_shr_fill_with_zeros() {
        assert_eq!(binary(3, 2, SHL), [12]);
        assert_eq!(binary(12, 2, SHR), [3]);
        assert_eq!(binary(-1, 1, SHR), [i64::MAX]);
    }

    #[test]
    fn sar_keeps_the_sign() {
        assert_eq!(binary(12, 2, SAR), [3]);
        assert_eq!(binary(-7, 1, SAR), [-4]);
    }

    #[test]
    fn a_shift_count_out_of_range_is_not_a_fault() {
        for n in [64, -1] {
            assert_eq!(binary(-1, n, SHL), [0]);
            assert_eq!(binary(-1, n, SHR), [0]);
            assert_eq!(binary(-1, n, SAR), [-1]);
            assert_eq!(binary(5, n, SAR), [0]);
        }
    }

    #[test]
    fn jmp_skips_what_is_between() {
        // Le saut passe par-dessus « pose 9, note ».
        let code = [
            JMP, 0, 4, PUSHI16, 0, 9, TRACE, JUMPDEST, PUSHI16, 0, 5, TRACE, HALT,
        ];
        assert_eq!(traced(&code), [5]);
    }

    #[test]
    fn a_jump_elsewhere_than_on_a_jumpdest_faults() {
        assert_eq!(run(&[JMP, 0, 0, HALT], 1000).fault, Some(Fault::BadJump));
        assert_eq!(run(&[JMP, 0, 50, HALT], 1000).fault, Some(Fault::BadJump));
    }

    /// Pose `c`, tente le saut, et note 9 seulement si le saut n'a pas eu lieu.
    fn jump_if(c: u8, opcode: u8) -> Vec<i64> {
        traced(&[
            PUSHI16, 0, c, opcode, 0, 4, PUSHI16, 0, 9, TRACE, JUMPDEST, HALT,
        ])
    }

    #[test]
    fn jz_jumps_only_on_zero() {
        assert_eq!(jump_if(0, JZ), []);
        assert_eq!(jump_if(1, JZ), [9]);
    }

    #[test]
    fn jnz_jumps_only_on_non_zero() {
        assert_eq!(jump_if(0, JNZ), [9]);
        assert_eq!(jump_if(1, JNZ), []);
    }

    #[test]
    fn jmpx_jumps_to_an_absolute_address() {
        // on vise le JUMPDEST en 8, donc le 9 est jamais noté
        let code = [
            PUSHI16, 0, 8, JMPX, PUSHI16, 0, 9, TRACE, JUMPDEST, PUSHI16, 0, 5, TRACE, HALT,
        ];
        assert_eq!(traced(&code), [5]);
    }

    #[test]
    fn jmpx_and_callx_refuse_a_bad_target() {
        // négatif, trop loin, et une case qui est pas un JUMPDEST
        for target in [-1, i64::MIN, 500, i64::MAX, 4] {
            for opcode in [JMPX, CALLX] {
                let (outcome, _) = turn(&[target], &[CONST, 0, 0, opcode, HALT], 1000);
                assert_eq!(outcome.fault, Some(Fault::BadJump), "cible {target}");
            }
        }
    }

    #[test]
    fn call_comes_back_right_after_itself() {
        // le sous-programme pose 7, puis on revient sur TRACE (même pas un JUMPDEST)
        let code = [CALL, 0, 2, TRACE, HALT, JUMPDEST, PUSHI16, 0, 7, RETURN];
        assert_eq!(traced(&code), [7]);
    }

    #[test]
    fn callx_comes_back_like_call() {
        let code = [
            PUSHI16, 0, 6, CALLX, TRACE, HALT, JUMPDEST, PUSHI16, 0, 7, RETURN,
        ];
        assert_eq!(traced(&code), [7]);
    }

    #[test]
    fn return_without_a_call_faults() {
        let outcome = run(&[RETURN], 1000);
        assert_eq!(outcome.fault, Some(Fault::CallStackUnderflow));
        assert_eq!(outcome.gas_used, 4);
    }

    #[test]
    fn the_calls_are_forgotten_on_the_next_turn() {
        // chaque tour laisse un appel ouvert : sans le reset, le 17e tour planterait
        let program = program(&[], &[CALL, 0, 0, JUMPDEST, HALT]);
        let mut machine = Machine::new(1000);
        for _turn in 1..=17 {
            let outcome = machine
                .run(&program, &mut Memory::new(), &mut Nobody)
                .unwrap();
            assert_eq!(outcome.fault, None);
        }
    }

    /// Un tour de `code` dans `World` : la faute et la trace.
    fn in_world(code: &[u8]) -> (Option<Fault>, Vec<i64>) {
        let mut machine = Machine::new(1000);
        let outcome = machine
            .run(&program(&[], code), &mut Memory::new(), &mut World)
            .unwrap();
        (outcome.fault, machine.trace().to_vec())
    }

    #[test]
    fn sense_pushes_the_answer_of_the_world() {
        assert_eq!(in_world(&[SENSE, 8, TRACE, HALT]), (None, vec![9]));
    }

    #[test]
    fn an_unknown_sensor_faults() {
        let (fault, _) = in_world(&[SENSE, 200, HALT]);
        assert_eq!(fault, Some(Fault::BadSensor));
    }

    #[test]
    fn a_robot_goes_only_where_there_is_no_wall() {
        // Note 5 (« j'avance ») sauf s'il y a un mur dans cette direction.
        let robot = |direction| {
            in_world(&[
                SENSE, 8, PUSHI16, 0, direction, AND, JNZ, 0, 4, PUSHI16, 0, 5, TRACE, JUMPDEST,
                HALT,
            ])
        };
        assert_eq!(robot(2), (None, vec![5])); // est : libre
        assert_eq!(robot(1), (None, vec![])); // nord : mur
    }

    #[test]
    fn act_pushes_one_when_the_action_succeeds() {
        let code = [PUSHI16, 0, 1, ACT, 0, TRACE, HALT];
        assert_eq!(in_world(&code), (None, vec![1]));
    }

    #[test]
    fn a_second_act_in_the_same_turn_faults() {
        let code = [PUSHI16, 0, 1, ACT, 0, ACT, 0, HALT];
        assert_eq!(in_world(&code).0, Some(Fault::AlreadyActed));
    }

    #[test]
    fn an_unknown_action_faults() {
        let code = [PUSHI16, 0, 1, ACT, 9, HALT];
        assert_eq!(in_world(&code).0, Some(Fault::BadAction));
    }

    #[test]
    fn the_machine_remembers_the_first_act_even_after_a_fault() {
        // le 2e ACT plante, mais on garde bien le premier (MOVE 1)
        let twice = program(&[], &[PUSHI16, 0, 1, ACT, 0, ACT, 0, HALT]);
        let mut machine = Machine::new(1000);
        machine.run(&twice, &mut Memory::new(), &mut World).unwrap();
        let first = Attempt {
            action: Action::Move,
            arg: 1,
            ok: true,
        };
        assert_eq!(machine.act(), Some(first));

        // tour suivant sans action : on repart de zéro
        let idle = program(&[], &[HALT]);
        machine.run(&idle, &mut Memory::new(), &mut World).unwrap();
        assert_eq!(machine.act(), None);
    }

    #[test]
    fn a_robot_can_act_again_on_the_next_turn() {
        let program = program(&[], &[PUSHI16, 0, 1, ACT, 0, HALT]);
        let mut machine = Machine::new(1000);
        for _turn in 1..=2 {
            let outcome = machine
                .run(&program, &mut Memory::new(), &mut World)
                .unwrap();
            assert_eq!(outcome.fault, None);
        }
    }

    #[test]
    fn a_comparison_short_of_values_underflows_and_has_paid() {
        for opcode in [EQ, LT, GT] {
            let outcome = run(&[PUSHI16, 0, 1, opcode, HALT], 1000);
            assert_eq!(outcome.fault, Some(Fault::StackUnderflow), "{opcode:#04x}");
            assert_eq!(outcome.gas_used, 3, "{opcode:#04x}");
        }
        let outcome = run(&[NOT, HALT], 1000);
        assert_eq!(outcome.fault, Some(Fault::StackUnderflow));
        assert_eq!(outcome.gas_used, 2);
    }

    #[test]
    fn store_writes_a_cell_and_load_reads_it_back() {
        let mut memory = Memory::new();
        let code = [
            PUSHI16, 0, 42, STORE, 7, LOAD, 7, TRACE, LOAD, 8, TRACE, HALT,
        ];
        let (outcome, trace) = turn_on(&mut memory, &[], &code);
        assert_eq!(outcome.fault, None);
        assert_eq!(trace, [42, 0]);
        assert_eq!(memory.load(7), Ok(42));
    }

    #[test]
    fn storex_and_loadx_take_the_address_from_the_stack() {
        // `v addr --` : l'adresse est au sommet, la valeur dessous.
        let mut memory = Memory::new();
        let code = [
            PUSHI16, 0, 42, PUSHI16, 0, 255, STOREX, PUSHI16, 0, 255, LOADX, TRACE, HALT,
        ];
        let (outcome, trace) = turn_on(&mut memory, &[], &code);
        assert_eq!(outcome.fault, None);
        assert_eq!(trace, [42]);
        assert_eq!(memory.load(255), Ok(42));
        assert_eq!(memory.load(42), Ok(0));
    }

    #[test]
    fn the_memory_outlives_the_turn() {
        let mut memory = Memory::new();
        turn_on(&mut memory, &[], &[PUSHI16, 0, 9, STORE, 3, HALT]);
        let (_, trace) = turn_on(&mut memory, &[], &[LOAD, 3, TRACE, HALT]);
        assert_eq!(trace, [9]);
    }

    #[test]
    fn an_address_outside_the_memory_is_out_of_bounds() {
        // 256 et -1 : les deux adresses juste à côté de `0..=255`.
        for addr in [256, -1] {
            let mut memory = Memory::new();
            let (outcome, _) = turn_on(&mut memory, &[addr], &[CONST, 0, 0, LOADX, HALT]);
            assert_eq!(outcome.fault, Some(Fault::OutOfBounds), "LOADX {addr}");
            assert_eq!(outcome.gas_used, 5, "LOADX {addr}");

            let code = [PUSHI16, 0, 42, CONST, 0, 0, STOREX, HALT];
            let (outcome, _) = turn_on(&mut memory, &[addr], &code);
            assert_eq!(outcome.fault, Some(Fault::OutOfBounds), "STOREX {addr}");
            assert_eq!(outcome.gas_used, 7, "STOREX {addr}");
            assert_eq!(memory, Memory::new(), "STOREX {addr}");
        }
    }

    #[test]
    fn a_store_short_of_values_underflows_and_never_goes_out_of_bounds() {
        let outcome = run(&[STORE, 0, HALT], 1000);
        assert_eq!(outcome.fault, Some(Fault::StackUnderflow));
        assert_eq!(outcome.gas_used, 4);

        let outcome = run(&[LOADX, HALT], 1000);
        assert_eq!(outcome.fault, Some(Fault::StackUnderflow));
        assert_eq!(outcome.gas_used, 4);

        // Une adresse invalide mais pas de valeur : c'est la valeur qui manque.
        let (outcome, _) = turn(&[256], &[CONST, 0, 0, STOREX, HALT], 1000);
        assert_eq!(outcome.fault, Some(Fault::StackUnderflow));
        assert_eq!(outcome.gas_used, 6);
    }

    #[test]
    fn a_fault_leaves_the_earlier_writes_in_the_memory() {
        // La machine ne restaure rien : c'est le travail de l'appelant (D-012).
        let mut memory = Memory::new();
        let (outcome, _) = turn_on(&mut memory, &[], &[PUSHI16, 0, 9, STORE, 3, DROP]);
        assert_eq!(outcome.fault, Some(Fault::StackUnderflow));
        assert_eq!(memory.load(3), Ok(9));
    }

    #[test]
    fn gas_pushes_what_is_left_after_its_own_charge() {
        // B.7 : au budget 1000, un `GAS` en `pc = 0` empile 998.
        assert_eq!(traced(&[GAS, TRACE, HALT]), [998]);
        // `JUMPDEST` 1, `GAS` 2 : il reste 997.
        assert_eq!(traced(&[JUMPDEST, GAS, TRACE, HALT]), [997]);
        // Un budget de 2 exactement : `GAS` passe et lit zéro.
        let (outcome, _) = turn(&[], &[GAS, HALT], 2);
        assert_eq!((outcome.fault, outcome.gas_used), (None, 2));
    }

    #[test]
    fn gas_on_a_full_stack_overflows() {
        let full = [PUSHI16, 0, 1].repeat(64);
        let outcome = run(&[&full[..], &[GAS, HALT]].concat(), 1000);
        assert_eq!(outcome.fault, Some(Fault::StackOverflow));
        assert_eq!(outcome.gas_used, 66);
    }

    #[test]
    fn rand_pushes_what_the_environment_drew() {
        let program = program(&[], &[RAND, TRACE, RAND, TRACE, HALT]);
        let mut machine = Machine::new(1000);
        let mut dice = Dice {
            draws: vec![4, -7],
            asked: 0,
        };
        let outcome = machine.run(&program, &mut Memory::new(), &mut dice);
        // Deux `RAND` à 5, deux `TRACE` à 1.
        assert_eq!(
            outcome,
            Ok(Outcome {
                gas_used: 12,
                fault: None
            })
        );
        assert_eq!(machine.trace(), [4, -7]);
        assert_eq!(dice.asked, 2);
    }

    #[test]
    fn a_silent_environment_abandons_the_turn_without_an_outcome() {
        let program = program(&[], &[RAND, HALT]);
        let mut machine = Machine::new(1000);
        let outcome = machine.run(&program, &mut Memory::new(), &mut Nobody);
        assert_eq!(outcome, Err(Unavailable));
    }

    #[test]
    fn a_rand_refused_for_gas_asks_nothing() {
        let program = program(&[], &[RAND, HALT]);
        let mut machine = Machine::new(4);
        let mut dice = Dice {
            draws: vec![4],
            asked: 0,
        };
        let outcome = machine
            .run(&program, &mut Memory::new(), &mut dice)
            .unwrap();
        assert_eq!(outcome.fault, Some(Fault::OutOfGas));
        assert_eq!(dice.asked, 0);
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
