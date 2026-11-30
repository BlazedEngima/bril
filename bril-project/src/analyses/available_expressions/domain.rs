use std::fmt::{Debug, Display, Formatter, Result};

use crate::analyses::core::{DataFlowDomain, domain::DataFlowSet, elements::SymbolicExpression};

#[repr(transparent)]
#[derive(Default, Debug, Clone, Eq, PartialEq)]
pub struct AvailableExpressions {
    pub expressions: DataFlowSet<SymbolicExpression>,
}

impl DataFlowDomain for AvailableExpressions {
    fn merge(&mut self, other: &Self) {
        self.expressions
            .retain(|expr| other.expressions.contains(expr));
    }
}

impl Display for AvailableExpressions {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "{}", self.expressions)
    }
}
