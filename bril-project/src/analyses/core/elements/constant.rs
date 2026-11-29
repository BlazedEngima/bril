use std::fmt::{Debug, Display, Formatter, Result};

use crate::{analyses::core::DataFlowValue, common::types::ConstantType};

#[derive(Debug, Default, Clone, Hash, PartialEq, Eq)]
pub enum LatticeValue {
    #[default]
    Undefined,
    Constant(ConstantType),
    Overdefined,
}

impl Display for LatticeValue {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::Undefined | Self::Overdefined => write!(f, "?"),
            Self::Constant(v) => write!(f, "{v}"),
        }
    }
}

impl DataFlowValue for LatticeValue {}

impl LatticeValue {
    #[must_use]
    pub fn merge(&self, other: &Self) -> Self {
        match (self, other) {
            (Self::Undefined, Self::Undefined) => Self::Undefined,
            (Self::Undefined, other) | (other, Self::Undefined) => other.clone(),
            (Self::Constant(a), Self::Constant(b)) if a == b => Self::Constant(a.clone()),

            _ => Self::Overdefined,
        }
    }
}
