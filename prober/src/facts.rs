//! Facts with the evidence for each one.

use serde::{Deserialize, Serialize};
use std::fmt::Debug;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fact<T> {
    Known {
        value: T,
        evidence: String,
    },
    /// The compiler replaces the instruction with others.
    Emulated {
        evidence: String,
    },
    Unsupported {
        evidence: String,
    },
    Undetermined {
        evidence: String,
    },
}

impl<T> Fact<T> {
    pub fn evidence_mut(&mut self) -> &mut String {
        match self {
            Self::Known { evidence, .. }
            | Self::Emulated { evidence }
            | Self::Unsupported { evidence }
            | Self::Undetermined { evidence } => evidence,
        }
    }

    /// Gives a known fact a value that comes from its evidence.
    pub fn and_then<U>(self, value: impl FnOnce(&str) -> U) -> Fact<U> {
        match self {
            Self::Known { evidence, .. } => Fact::Known {
                value: value(&evidence),
                evidence,
            },
            Self::Emulated { evidence } => Fact::Emulated { evidence },
            Self::Unsupported { evidence } => Fact::Unsupported { evidence },
            Self::Undetermined { evidence } => Fact::Undetermined { evidence },
        }
    }
}

/// One matrix multiply instruction form.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tile<T = ()> {
    pub op: String,
    pub input: String,
    pub shape: [usize; 3],
    pub fact: Fact<T>,
}

/// One operation, named as in the crate's `Op`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Instruction<T = ()> {
    pub op: String,
    pub fact: Fact<T>,
}

/// The facts from one toolchain.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Facts<C> {
    pub toolchain: String,
    pub chips: Vec<C>,
}

/// More group memory than any chip has.
const TOO_MUCH_GROUP: usize = 1 << 30;

/// Takes the limit from the error, then compiles on each side of it.
pub fn group_bytes(
    compile: impl Fn(usize) -> Result<(), String>,
    limit: impl Fn(&str) -> Option<usize>,
) -> Fact<usize> {
    let Err(evidence) = compile(TOO_MUCH_GROUP) else {
        return Fact::Undetermined {
            evidence: format!("the compiler accepts {TOO_MUCH_GROUP} bytes"),
        };
    };
    let Some(value) = limit(&evidence) else {
        return Fact::Undetermined { evidence };
    };
    if let Err(evidence) = compile(value) {
        return Fact::Undetermined { evidence };
    }
    match compile(value + 16) {
        Ok(()) => Fact::Undetermined {
            evidence: format!("{} bytes compile above the limit {value}", value + 16),
        },
        Err(evidence) => Fact::Known { value, evidence },
    }
}

/// An operation is known only when the machine code has one of `names`.
/// Only an error in `refusals` means "unsupported".
pub fn instruction(
    compiled: Result<String, String>,
    names: &[&str],
    refusals: &[&str],
) -> Fact<()> {
    match compiled {
        Ok(asm) => match asm.lines().find(|l| names.iter().any(|n| l.contains(n))) {
            Some(line) => Fact::Known {
                value: (),
                evidence: line.split_whitespace().collect::<Vec<_>>().join(" "),
            },
            None => Fact::Emulated {
                evidence: format!("compiles without {}", names.join(" or ").trim()),
            },
        },
        Err(evidence) => match refusals.iter().any(|r| evidence.contains(r)) {
            true => Fact::Unsupported { evidence },
            false => Fact::Undetermined { evidence },
        },
    }
}

/// A form that no chip accepts points to an error in its probe.
pub fn check_forms<'a, T: 'a + Debug>(tiles: impl Iterator<Item = &'a Tile<T>> + Clone) {
    for tile in tiles.clone() {
        let same = |t: &&Tile<T>| t.op == tile.op && t.input == tile.input && t.shape == tile.shape;
        let accepted = tiles
            .clone()
            .filter(same)
            .any(|t| matches!(t.fact, Fact::Known { .. }));
        assert!(accepted, "no chip accepts {}: {:?}", tile.op, tile.fact);
    }
}

/// An operation that no chip has points to an error in its probe.
pub fn check_ops<'a, T: 'a>(ops: impl Iterator<Item = &'a Instruction<T>> + Clone) {
    let mut missing = Vec::new();
    for op in ops.clone() {
        let same = |i: &&Instruction<T>| i.op == op.op;
        let mut facts = ops.clone().filter(same).map(|i| &i.fact);
        if !facts.any(|f| matches!(f, Fact::Known { .. })) && !missing.contains(&&op.op) {
            missing.push(&op.op);
        }
    }
    assert!(missing.is_empty(), "no chip has {missing:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_probe_error_is_not_a_refusal() {
        let refusals = ["not supported"];
        let error = |text: &str| instruction(Err(text.into()), &["mma"], &refusals);
        assert!(matches!(error("wrong type"), Fact::Undetermined { .. }));
        assert!(matches!(
            error("mma not supported"),
            Fact::Unsupported { .. }
        ));
    }

    #[test]
    fn other_instructions_mean_emulation() {
        let compiled = |asm: &str| instruction(Ok(asm.into()), &["mma"], &[]);
        assert!(matches!(compiled("add\nmul"), Fact::Emulated { .. }));
        assert!(matches!(compiled("add\n mma r1"), Fact::Known { .. }));
    }
}
