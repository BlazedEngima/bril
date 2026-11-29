use bril_rs::Instruction;

use crate::{
    analyses::{
        core::{DataFlowAnalysisTrait, Forward},
        defined_variables::domain::DefinedVariables,
    },
    ir::BasicBlock,
};

#[derive(Default, Debug, Copy, Clone)]
pub struct DefinedVariablesAnalysis;

impl DefinedVariablesAnalysis {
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
}

impl DataFlowAnalysisTrait<Forward> for DefinedVariablesAnalysis {
    type Domain = DefinedVariables;

    fn init(&self) -> Self::Domain {
        DefinedVariables::default()
    }

    fn transfer(&self, block: &BasicBlock, input: &Self::Domain) -> Self::Domain {
        let mut output = input.clone();

        for instruction in block.get_instrs() {
            if let Some(variable) = Self::get_var_destination(instruction) {
                output.variables.insert(variable.into());
            }
        }

        output
    }
}
