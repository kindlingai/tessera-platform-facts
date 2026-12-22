//! The facts file, with the evidence for each fact.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fact<T> {
    Known { value: T, evidence: String },
    Unsupported { evidence: String },
    Undetermined { evidence: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Registers {
    pub total: usize,
    pub granule: usize,
    pub waves: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tile {
    pub builtin: String,
    pub input: String,
    pub shape: [usize; 3],
    pub fact: Fact<()>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mode {
    pub lanes: usize,
    pub registers: Fact<Registers>,
    pub tiles: Vec<Tile>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Chip {
    pub arch: String,
    pub default_lanes: Fact<usize>,
    pub group_bytes: Fact<usize>,
    pub modes: Vec<Mode>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Facts {
    pub llvm: String,
    pub chips: Vec<Chip>,
}
