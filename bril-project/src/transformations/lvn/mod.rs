mod core;
mod table;
mod value_num;

pub use core::LocalValueNumbering;
pub use table::LVNTable;
pub use value_num::ValueNumber;

use crate::common::types::Expression;

pub type LVNExpression = Expression<ValueNumber>;
