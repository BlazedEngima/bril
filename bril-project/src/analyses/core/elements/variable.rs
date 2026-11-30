use std::{
    borrow::Borrow,
    fmt::{Debug, Display, Formatter, Result},
};

use crate::analyses::core::DataFlowElement;

#[repr(transparent)]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, Ord, PartialOrd)]
pub struct Variable {
    pub variable: String,
}

impl DataFlowElement for Variable {}

impl Borrow<str> for Variable {
    fn borrow(&self) -> &str {
        &self.variable
    }
}

impl Display for Variable {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "{}", self.variable)
    }
}

impl From<&str> for Variable {
    fn from(value: &str) -> Self {
        Self {
            variable: value.to_owned(),
        }
    }
}

impl From<String> for Variable {
    fn from(value: String) -> Self {
        Self { variable: value }
    }
}

impl From<Variable> for String {
    fn from(value: Variable) -> Self {
        value.variable
    }
}
