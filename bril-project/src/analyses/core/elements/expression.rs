use std::fmt::{Debug, Display, Formatter, Result};

use crate::{
    analyses::core::{DataFlowElement, elements::Variable},
    common::types::{ConstantValue, Expression},
};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ExpressionOperand {
    Variable(Variable),
    Constant(ConstantValue),
}

impl Display for ExpressionOperand {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::Variable(variable) => write!(f, "{variable}"),
            Self::Constant(constant) => write!(f, "{constant}"),
        }
    }
}

#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct SymbolicExpression {
    expr: Expression<ExpressionOperand>,
}

impl DataFlowElement for SymbolicExpression {}

impl Display for SymbolicExpression {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "{}", self.expr)
    }
}
