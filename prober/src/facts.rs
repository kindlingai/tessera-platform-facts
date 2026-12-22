//! Facts with the evidence for each one.

use serde::{Deserialize, Serialize};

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

/// One matrix multiply instruction form.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tile {
    pub op: String,
    pub input: String,
    pub shape: [usize; 3],
    pub fact: Fact<()>,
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

/// A tile is known only when the machine code has the matrix instruction.
/// Only an error in `refusals` means "unsupported".
pub fn tile(compiled: Result<String, String>, instruction: &str, refusals: &[&str]) -> Fact<()> {
    match compiled {
        Ok(asm) => match asm.lines().find(|l| l.contains(instruction)) {
            Some(line) => Fact::Known {
                value: (),
                evidence: line.split_whitespace().collect::<Vec<_>>().join(" "),
            },
            None => Fact::Emulated {
                evidence: format!("compiles without {}", instruction.trim()),
            },
        },
        Err(evidence) => match refusals.iter().any(|r| evidence.contains(r)) {
            true => Fact::Unsupported { evidence },
            false => Fact::Undetermined { evidence },
        },
    }
}

/// A form that no chip accepts points to an error in its probe.
pub fn check_forms<'a>(tiles: impl Iterator<Item = &'a Tile> + Clone) {
    for tile in tiles.clone() {
        let same = |t: &&Tile| t.op == tile.op && t.input == tile.input && t.shape == tile.shape;
        let accepted = tiles
            .clone()
            .filter(same)
            .any(|t| matches!(t.fact, Fact::Known { .. }));
        assert!(accepted, "no chip accepts {}: {:?}", tile.op, tile.fact);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_probe_error_is_not_a_refusal() {
        let refusals = ["not supported"];
        let error = |text: &str| tile(Err(text.into()), "mma", &refusals);
        assert!(matches!(error("wrong type"), Fact::Undetermined { .. }));
        assert!(matches!(
            error("mma not supported"),
            Fact::Unsupported { .. }
        ));
    }

    #[test]
    fn other_instructions_mean_emulation() {
        let compiled = |asm: &str| tile(Ok(asm.into()), "mma", &[]);
        assert!(matches!(compiled("add\nmul"), Fact::Emulated { .. }));
        assert!(matches!(compiled("add\n mma r1"), Fact::Known { .. }));
    }
}
