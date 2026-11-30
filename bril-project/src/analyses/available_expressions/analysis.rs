use bril_rs::{Instruction, ValueOps};

use crate::{
    analyses::{
        available_expressions::domain::AvailableExpressions,
        core::{
            DataFlowAnalysisTrait, Forward,
            elements::{ExpressionOperand, SymbolicExpression, Variable},
        },
    },
    common::types::{ConstantType, ConstantValue, Expression},
    ir::BasicBlock,
};

#[derive(Default, Debug, Copy, Clone)]
pub struct AvailableExpressionsAnalysis;

impl AvailableExpressionsAnalysis {
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    fn get_expression(instr: &Instruction) -> Option<SymbolicExpression> {
        match instr {
            Instruction::Value { op, args, .. } if Self::is_pure_operation(op) => {
                let mut args: Vec<ExpressionOperand> = args
                    .iter()
                    .map(|arg| Self::get_expression_operand(arg))
                    .collect();

                // Normalize commutative operations.
                if Self::is_commutative(op) {
                    args.sort_unstable();
                }

                Some(SymbolicExpression {
                    expr: Expression {
                        op: op.to_owned(),
                        args,
                    },
                })
            }
            _ => None,
        }
    }

    const fn get_var_destination(instr: &Instruction) -> Option<&str> {
        match instr {
            Instruction::Constant { dest, .. } | Instruction::Value { dest, .. } => {
                Some(dest.as_str())
            }
            Instruction::Effect { .. } => None,
        }
    }

    const fn is_pure_operation(op: &ValueOps) -> bool {
        matches!(
            op,
            ValueOps::Add
                | ValueOps::Sub
                | ValueOps::Mul
                | ValueOps::Div
                | ValueOps::Eq
                | ValueOps::Lt
                | ValueOps::Gt
                | ValueOps::Le
                | ValueOps::Ge
                | ValueOps::Not
                | ValueOps::And
                | ValueOps::Or
                | ValueOps::Id
                | ValueOps::PtrAdd
                | ValueOps::Fadd
                | ValueOps::Fsub
                | ValueOps::Fmul
                | ValueOps::Fdiv
                | ValueOps::Feq
                | ValueOps::Flt
                | ValueOps::Fgt
                | ValueOps::Fle
                | ValueOps::Fge
                | ValueOps::Ceq
                | ValueOps::Clt
                | ValueOps::Cgt
                | ValueOps::Cle
                | ValueOps::Cge
                | ValueOps::Char2int
                | ValueOps::Int2char
                | ValueOps::Get
        )
    }

    const fn is_commutative(op: &ValueOps) -> bool {
        matches!(
            op,
            ValueOps::Add
                | ValueOps::Mul
                | ValueOps::Eq
                | ValueOps::And
                | ValueOps::Or
                | ValueOps::Fadd
                | ValueOps::Fmul
                | ValueOps::Feq
                | ValueOps::Ceq
        )
    }

    // Bril doesn't support constant and variable arguments in an value operation
    // If another IR representation is added or bril expands to support this, logic should be added
    // for constants.
    // Currently, it's a simple alphanumeric check
    fn get_expression_operand(arg: &str) -> ExpressionOperand {
        // Integer
        if let Ok(value) = arg.parse::<i64>() {
            return ExpressionOperand::Constant(ConstantValue {
                value: ConstantType::Int(value),
            });
        }

        // Float
        if let Ok(value) = arg.parse::<f64>() {
            return ExpressionOperand::Constant(ConstantValue {
                value: ConstantType::Float(value.to_bits()),
            });
        }

        // Boolean
        match arg {
            "true" => {
                return ExpressionOperand::Constant(ConstantValue {
                    value: ConstantType::Bool(true),
                });
            }
            "false" => {
                return ExpressionOperand::Constant(ConstantValue {
                    value: ConstantType::Bool(false),
                });
            }
            _ => {}
        }

        // Otherwise, treat it as a variable.
        ExpressionOperand::Variable(arg.into())
    }
}

impl DataFlowAnalysisTrait<Forward> for AvailableExpressionsAnalysis {
    type Domain = AvailableExpressions;

    fn init(&self) -> Self::Domain {
        AvailableExpressions::default()
    }

    fn transfer(&self, block: &BasicBlock, input: &Self::Domain) -> Self::Domain {
        let mut output = input.clone();

        for instruction in block.get_instrs() {
            // Generate the expression computed by this instruction.
            if let Some(expression) = Self::get_expression(instruction) {
                output.expressions.insert(expression);
            }

            // Kill expressions containing the assigned variable.
            if let Some(variable) = Self::get_var_destination(instruction) {
                let variable = Variable::from(variable);
                output
                    .expressions
                    .retain(|expression| !expression.uses(&variable));
            }
        }

        output
    }
}
