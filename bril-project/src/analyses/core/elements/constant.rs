use std::fmt::{Debug, Display, Formatter, Result};

use crate::{analyses::core::DataFlowValue, common::types::ConstantValue};

#[derive(Debug, Default, Clone, Hash, PartialEq, Eq)]
pub enum ConstantState {
    #[default]
    Undefined,
    Constant(ConstantValue),
    Overdefined,
}

impl Display for ConstantState {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::Undefined | Self::Overdefined => write!(f, "?"),
            Self::Constant(v) => write!(f, "{v}"),
        }
    }
}

impl DataFlowValue for ConstantState {}

impl ConstantState {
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
