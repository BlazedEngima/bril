use bril_rs::{Type, ValueOps};

use crate::transformations::lvn::ValueNumber;

/// The tuple struct for expressions in the LVN table
#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct Expression {
    pub op: ValueOps,
    pub args: Vec<ValueNumber>,
    pub op_type: Type,
}
