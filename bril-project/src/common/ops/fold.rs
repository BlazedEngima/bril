use bril_rs::ValueOps;

use crate::common::types::{ConstantType, ConstantValue, ExtractConstant};

pub struct FoldOperations;

impl FoldOperations {
    fn get_operands<T: ExtractConstant>(
        lhs: &ConstantValue,
        rhs: &ConstantValue,
    ) -> Option<(T, T)> {
        let lhs = T::extract(&lhs.value)?;
        let rhs = T::extract(&rhs.value)?;

        Some((lhs, rhs))
    }

    #[must_use]
    pub fn arithmetic(op: ValueOps, operands: &[&ConstantValue]) -> Option<ConstantValue> {
        let [lhs, rhs] = operands else {
            return None;
        };

        let (lhs, rhs) = Self::get_operands::<i64>(lhs, rhs)?;

        let result = match op {
            ValueOps::Add | ValueOps::Sub | ValueOps::Mul | ValueOps::Div => {
                let val = match op {
                    ValueOps::Add => lhs.wrapping_add(rhs),
                    ValueOps::Sub => lhs.wrapping_sub(rhs),
                    ValueOps::Mul => lhs.wrapping_mul(rhs),
                    ValueOps::Div => {
                        if rhs == 0 {
                            return None;
                        }
                        lhs.wrapping_div(rhs)
                    }
                    _ => unreachable!(),
                };

                ConstantType::Int(val)
            }

            ValueOps::Eq | ValueOps::Lt | ValueOps::Gt | ValueOps::Le | ValueOps::Ge => {
                let val = match op {
                    ValueOps::Eq => lhs == rhs,
                    ValueOps::Lt => lhs < rhs,
                    ValueOps::Gt => lhs > rhs,
                    ValueOps::Le => lhs <= rhs,
                    ValueOps::Ge => lhs >= rhs,
                    _ => unreachable!(),
                };

                ConstantType::Bool(val)
            }

            _ => return None,
        };

        Some(ConstantValue { value: result })
    }

    #[must_use]
    pub fn logical(op: ValueOps, operands: &[&ConstantValue]) -> Option<ConstantValue> {
        if op == ValueOps::Not {
            let [operand] = operands else {
                return None;
            };

            if let Some(val) = bool::extract(&operand.value) {
                return Some(ConstantValue {
                    value: ConstantType::Bool(!val),
                });
            }

            return None;
        }

        let [lhs, rhs] = operands else {
            return None;
        };

        let (lhs, rhs) = Self::get_operands::<bool>(lhs, rhs)?;

        let result = match op {
            ValueOps::And => match (lhs, rhs) {
                (false, _) | (_, false) => false,
                (true, true) => true,
            },

            ValueOps::Or => match (lhs, rhs) {
                (true, _) | (_, true) => true,
                (false, false) => false,
            },

            _ => return None,
        };

        Some(ConstantValue {
            value: ConstantType::Bool(result),
        })
    }
}
