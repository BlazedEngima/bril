use bril_rs::ValueOps;

/// The tuple struct for expressions in the LVN table
#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct Expression<T> {
    pub op: ValueOps,
    pub args: Vec<T>,
}
