use bril_rs::{Instruction, Literal, ValueOps};

use crate::{
    analyses::{
        constant_propagation::domain::ConstantMap,
        core::{
            DataFlowAnalysisTrait, Forward,
            elements::{ConstantState, Variable},
        },
    },
    common::{
        ops::FoldOperations,
        types::{ConstantType, ConstantValue},
    },
    ir::BasicBlock,
};

#[derive(Default, Debug, Copy, Clone)]
pub struct ConstantPropagationAnalysis;

impl ConstantPropagationAnalysis {
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    const fn get_var_destination(instr: &Instruction) -> Option<&str> {
        match instr {
            Instruction::Constant { dest, .. } | Instruction::Value { dest, .. } => {
                Some(dest.as_str())
            }
            Instruction::Effect { .. } => None,
        }
    }

    fn evaluate_operand(var: &str, domain: &ConstantMap) -> ConstantState {
        domain
            .variables
            .get(var)
            .cloned()
            .unwrap_or(ConstantState::Undefined)
    }

    const fn evaluate_constant(value: &Literal) -> ConstantState {
        let value = match value {
            Literal::Int(v) => ConstantType::Int(*v),
            Literal::Bool(v) => ConstantType::Bool(*v),
            Literal::Float(v) => ConstantType::Float(v.to_bits()),
            Literal::Char(v) => ConstantType::Char(*v),
        };

        ConstantState::Constant(ConstantValue { value })
    }

    /// Evaluates the abstract states of an instruction's operands.
    ///
    /// Operand evaluation follows these rules:
    /// - If any operand is `Overdefined`, the result is `Overdefined`.
    /// - Otherwise, if any operand is `Undefined`, the result is `Undefined`.
    /// - Otherwise, all operands are constants and the operation can be evaluated,
    ///   producing `Constant(result)`.
    ///
    /// Note: This describes transfer-function semantics, not lattice merging.
    /// Merging operand states from different control-flow paths follows separate
    /// rules.
    fn fold(op: ValueOps, operands: &[ConstantState]) -> ConstantState {
        use ConstantState::{Constant, Overdefined, Undefined};

        let mut constants = Vec::with_capacity(operands.len());
        for operand in operands {
            match operand {
                Constant(value) => constants.push(value),
                Undefined => return Undefined,
                Overdefined => return Overdefined,
            }
        }

        FoldOperations::arithmetic(op, &constants)
            .or_else(|| FoldOperations::logical(op, &constants))
            .map_or(Overdefined, ConstantState::Constant)
    }
}

impl DataFlowAnalysisTrait<Forward> for ConstantPropagationAnalysis {
    type Domain = ConstantMap;

    fn init(&self) -> Self::Domain {
        ConstantMap::default()
    }

    fn transfer(&self, block: &BasicBlock, output: &Self::Domain) -> Self::Domain {
        let mut result = output.clone();

        for instr in block.get_instrs() {
            let Some(dest) = Self::get_var_destination(instr) else {
                continue;
            };

            let value = match instr {
                Instruction::Constant { value, .. } => Self::evaluate_constant(value),

                Instruction::Value { op, args, .. } => {
                    let operands: Vec<_> = args
                        .iter()
                        .map(|arg| Self::evaluate_operand(arg, &result))
                        .collect();

                    Self::fold(*op, &operands)
                }

                Instruction::Effect { .. } => unreachable!(),
            };

            result.variables.insert(
                Variable {
                    variable: dest.to_string(),
                },
                value,
            );
        }

        result
    }
}
