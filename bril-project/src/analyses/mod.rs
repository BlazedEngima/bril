mod available_expressions;
mod constant_propagation;
pub mod core;
mod defined_variables;
mod live_variables;
mod reaching_definitions;

pub use available_expressions::analysis::AvailableExpressionsAnalysis;
pub use constant_propagation::analysis::ConstantPropagationAnalysis;
pub use defined_variables::analysis::DefinedVariablesAnalysis;
pub use live_variables::analysis::LiveVariablesAnalysis;
pub use reaching_definitions::analysis::ReachingDefinitionsAnalysis;

use crate::{
    analyses::core::{DataFlowAnalysisTrait, DataFlowDirection, WorkList},
    ir::ProgramCFG,
};

#[derive(Debug, Clone)]
pub enum DFAPass {
    ReachingDefinitions(ReachingDefinitionsAnalysis),
    DefinedVariables(DefinedVariablesAnalysis),
    LiveVariables(LiveVariablesAnalysis),
    ConstantPropagation(ConstantPropagationAnalysis),
    AvailableExpressions(AvailableExpressionsAnalysis),
}

impl DFAPass {
    pub fn run(&self, cfg: &ProgramCFG) {
        match self {
            Self::ReachingDefinitions(analysis) => Self::execute(cfg, analysis),
            Self::DefinedVariables(analysis) => Self::execute(cfg, analysis),
            Self::LiveVariables(analysis) => Self::execute(cfg, analysis),
            Self::ConstantPropagation(analysis) => Self::execute(cfg, analysis),
            Self::AvailableExpressions(analysis) => Self::execute(cfg, analysis),
        }
    }

    fn execute<T, D>(cfg: &ProgramCFG, analysis: &T)
    where
        D: DataFlowDirection,
        T: DataFlowAnalysisTrait<D>,
    {
        let results = WorkList::run(cfg, analysis);
        WorkList::print(cfg, &results);
    }
}
