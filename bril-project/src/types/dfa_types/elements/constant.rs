use std::fmt::{Debug, Display, Formatter, Result};

use crate::types::{ConstantValue, DataFlowValue};

#[derive(Debug, Default, Clone, Hash, PartialEq, Eq)]
pub enum LatticeValue {
    #[default]
    Undefined,
    Constant(ConstantValue),
    Overdefined,
}

impl Display for LatticeValue {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            LatticeValue::Undefined | LatticeValue::Overdefined => write!(f, "?"),
            LatticeValue::Constant(v) => write!(f, "{v}"),
        }
    }
}

impl DataFlowValue for LatticeValue {}
