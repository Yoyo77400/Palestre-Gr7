//! La machine face aux cas du corpus public qu'elle sait déjà jouer
//!
//! Les programmes sont ceux de `crates/pbc/tests/corpus/`. Les résultats
//! attendus sont recopiés à la main des `expected.json` du corpus 1.9.0 : ce
//! tableau est provisoire, le banc de conformité les lira lui-même.

use std::fs;
use std::path::Path;

use pbc::Program;
use vm::{Action, Environment, Fault, Machine, Memory, Unavailable};

/// Aucun de ces cas ne pose de question à l'environnement.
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

/// Le budget d'un cas qui n'en précise pas (`corpus/FORMAT.md`).
const DEFAULT_BUDGET: u16 = 1000;

/// Cas, `gas_used`, `fault`, `trace`. Une ligne par cas : le tableau se relit
/// à côté des `expected.json`.
#[rustfmt::skip]
const CASES: [(&str, u16, Option<Fault>, &[i64]); 47] = [
    ("004-decode-unknown-opcode",                         2, Some(Fault::BadOpcode),      &[1]),
    ("005-decode-truncated-operand",                      2, Some(Fault::Truncated),      &[7]),
    ("007-decode-pc-past-end",                            3, Some(Fault::PcOutOfRange),   &[5]),
    ("008-stack-overflow",                               65, Some(Fault::StackOverflow),  &[]),
    ("009-stack-underflow",                               1, Some(Fault::StackUnderflow), &[]),
    ("010-stack-over-on-one-value",                       2, Some(Fault::StackUnderflow), &[]),
    ("011-arith-wrapping-add",                            5, None,                        &[i64::MIN]),
    ("012-arith-min-divided-by-minus-one",               20, None,                        &[i64::MIN, 0]),
    ("013-arith-signed-remainder",                       20, None,                        &[-1, -2]),
    ("014-arith-div-by-zero",                             9, Some(Fault::DivByZero),      &[]),
    ("040-degenerate-empty-constant-table",               1, Some(Fault::BadConst),       &[]),
    ("046-stack-rot-turns-three-deep",                    7, None,                        &[1, 3, 2]),
    ("046b-stack-rot-turns-three-deep",                   3, Some(Fault::StackUnderflow), &[]),
    ("047b-stack-constx-reads-the-table-by-computation",  2, Some(Fault::StackUnderflow), &[]),
    ("048-stack-constx-outside-the-table",                3, Some(Fault::BadConst),       &[]),
    ("055-gas-reports-what-is-left-after-its-charge",    11, None,                        &[998, 995, 990]),
    ("062-gas-load-and-store-cost-one-less-than-the-popped-forms", 9, None,               &[5]),
    ("063-fault-store-on-an-empty-stack-underflows",      4, Some(Fault::StackUnderflow), &[]),
    ("202-arith-the-four-operations",                    39, None,                        &[22, 12, 85, 3, 2, -3]),
    ("203-arith-comparisons",                            28, None,                        &[1, 0, 1, 0, 1, 0]),
    ("204-stack-memory-within-a-turn",                   32, None,                        &[42, 9, 42]),
    ("044-bitwise-and-or-xor-bnot",                      17, None,                        &[4, 14, 10]),
    ("044b-bitwise-and-or-xor-bnot",                     16, None,                        &[1, -1, 0, -6]),
    ("045-bitwise-shifts-are-logical",                   24, None,                        &[i64::MAX, 4611686018427387902, 4611686018427387904]),
    ("045b-bitwise-shifts-are-logical",                  21, None,                        &[0, 0, 1]),
    ("049-bitwise-sar-propagates-the-sign",              27, None,                        &[-4, 9223372036854775804, -1]),
    ("049b-bitwise-sar-propagates-the-sign",             28, None,                        &[-4, -3, 3]),
    ("050-bitwise-sar-past-the-width",                   27, None,                        &[-1, 0, -1]),
    ("050b-bitwise-sar-past-the-width",                  24, None,                        &[0, 0, -1]),
    ("211-bitwise-flags",                                37, None,                        &[5, 4, 0, 4, 12, 3]),
    ("006-decode-jump-into-operand",                      3, None,                        &[]),
    ("019-jump-base-is-the-next-instruction",             5, None,                        &[1]),
    ("020-jump-out-of-bounds",                            4, Some(Fault::BadJump),        &[1]),
    ("021-jump-onto-the-last-byte",                       3, Some(Fault::PcOutOfRange),   &[]),
    ("022-jump-tight-loop",                              29, None,                        &[2, 1, 0]),
    ("208-jump-sum-in-a-loop",                           64, None,                        &[15]),
    ("212-gas-a-loop-that-watches-its-budget",          115, None,                        &[8]),
    ("023-call-stack-overflow",                         118, Some(Fault::CallStackOverflow), &[]),
    ("024-call-return-without-a-frame",                  17, Some(Fault::CallStackUnderflow), &[7]),
    ("051-jump-jmpx-target-is-absolute",                  7, None,                        &[7]),
    ("052-jump-jmpx-target-out-of-range",                 4, Some(Fault::BadJump),        &[]),
    ("052b-jump-jmpx-target-out-of-range",                4, Some(Fault::BadJump),        &[]),
    ("053-jump-jmpx-target-without-the-marker",           4, Some(Fault::BadJump),        &[]),
    ("053b-jump-jmpx-target-without-the-marker",          7, None,                        &[9]),
    ("054-call-callx-returns-like-call",                 15, None,                        &[42]),
    ("054b-call-callx-returns-like-call",                 7, Some(Fault::StackUnderflow), &[]),
    ("209-call-a-subroutine-twice",                      32, None,                        &[9, 144]),
];

#[test]
fn the_machine_agrees_with_the_corpus_on_the_cases_it_can_play() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../pbc/tests/corpus");
    for (name, gas_used, fault, trace) in CASES {
        let bytes = fs::read(dir.join(format!("{name}.pbc"))).unwrap();
        let program = Program::load(&bytes).unwrap();
        let mut machine = Machine::new(DEFAULT_BUDGET);
        let outcome = machine
            .run(&program, &mut Memory::new(), &mut Nobody)
            .unwrap();
        assert_eq!(outcome.gas_used, gas_used, "{name} : gas_used");
        assert_eq!(outcome.fault, fault, "{name} : fault");
        assert_eq!(machine.trace(), trace, "{name} : trace");
    }
}
