use std::fmt::{Display, Formatter, Result};

use bril_rs::ValueOps;

/// The tuple struct for expressions in the LVN table
#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct Expression<T: Display> {
    pub op: ValueOps,
    pub args: Vec<T>,
}

impl<T: Display> Display for Expression<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "{}(", self.op)?;

        for (i, arg) in self.args.iter().enumerate() {
            if i > 0 {
                write!(f, ", ")?;
            }

            write!(f, "{arg}")?;
        }

        write!(f, ")")
    }
}
