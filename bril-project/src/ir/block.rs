use ahash::HashSet;
use bril_rs::Instruction;
use std::fmt::{Debug, Display, Formatter, Result};

use crate::{common::types::BitSet, ir::BlockId};

/// Struct representation of a Basic Block in the control flow graph
#[derive(Default, Debug, Clone)]
pub struct BasicBlock {
    id: BlockId,                // Used for mapping for label to block id
    instrs: Vec<Instruction>,   // Vector of instructions within the basic block
    successors: Vec<BlockId>,   // Vector of successors (edges) of this basic block
    predecessors: Vec<BlockId>, // Vector of predecessors (edges) to this basic block
}

impl BasicBlock {
    #[must_use]
    pub fn new(id: impl Into<BlockId>) -> Self {
        Self {
            id: id.into(),
            instrs: Vec::new(),
            successors: Vec::new(),
            predecessors: Vec::new(),
        }
    }

    #[must_use]
    pub const fn get_id(&self) -> BlockId {
        self.id
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.instrs.is_empty()
    }

    #[must_use]
    pub const fn has_successors(&self) -> bool {
        !self.successors.is_empty()
    }

    pub fn clear(&mut self) {
        self.instrs.clear();
        self.successors.clear();
        self.id = BlockId(0);
    }

    pub fn set_id(&mut self, id: impl Into<BlockId>) {
        self.id = id.into();
    }

    pub fn insert_instr(&mut self, instr: Instruction) {
        self.instrs.push(instr);
    }

    #[must_use]
    pub fn get_instrs(&self) -> &[Instruction] {
        &self.instrs
    }

    pub fn get_instrs_mut(&mut self) -> &mut [Instruction] {
        &mut self.instrs
    }

    #[must_use]
    pub fn into_instrs(self) -> Vec<Instruction> {
        self.instrs
    }

    #[must_use]
    pub fn get_successors(&self) -> &[BlockId] {
        &self.successors
    }

    pub fn insert_successor(&mut self, successor: impl Into<BlockId>) {
        self.successors.push(successor.into());
    }

    pub fn set_successor(&mut self, successors: Vec<BlockId>) {
        self.successors = successors;
    }

    #[must_use]
    pub fn get_predecessors(&self) -> &[BlockId] {
        &self.predecessors
    }

    pub fn insert_predecessor(&mut self, predecessor: impl Into<BlockId>) {
        self.predecessors.push(predecessor.into());
    }

    pub fn set_predecessor(&mut self, predecessor: Vec<impl Into<BlockId>>) {
        self.predecessors = predecessor.into_iter().map(Into::into).collect();
    }

    pub fn clear_predecessor(&mut self) {
        self.predecessors.clear();
    }

    pub fn eliminate_dead_code(&mut self, live_vars: &mut HashSet<String>) {
        let mask = self.find_unused_defs(live_vars);
        self.delete_instructions(&mask);
    }

    fn delete_instructions(&mut self, mask: &BitSet) {
        let mut idx = 0;
        self.instrs.retain(|_| {
            let keep = mask.is_keep(idx);
            idx += 1;
            keep
        });
    }

    fn find_unused_defs(&self, live_vars: &mut HashSet<String>) -> BitSet {
        live_vars.clear();
        let mut mask = BitSet::new_all_false(self.instrs.len());

        // Iterate backwards to get the usage first before the definition.
        for (idx, instr) in self.instrs.iter().enumerate().rev() {
            match instr {
                Instruction::Effect { args, .. } => {
                    mask.mark_keep(idx);
                    for arg in args {
                        live_vars.insert(arg.clone());
                    }
                }

                Instruction::Constant { dest, .. } | Instruction::Value { dest, .. } => {
                    let dest_str = dest.as_str();

                    // Redefinition occurs
                    if live_vars.contains(dest_str) {
                        mask.mark_keep(idx);

                        // `dest` is re-defined here, so earlier assignments to `dest` are killed
                        live_vars.remove(dest_str);

                        // If it has argument dependencies, those args are now live
                        if let Instruction::Value { args, .. } = instr {
                            for arg in args {
                                live_vars.insert(arg.clone());
                            }
                        }
                    }
                }
            }
        }

        mask
    }
}

/// Full debugging information of Block
impl Display for BasicBlock {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        writeln!(f, "  instructions:")?;

        for instr in &self.instrs {
            writeln!(f, "    {instr}")?;
        }

        writeln!(f)?;
        write!(f, "  successors: [")?;

        let mut first = true;
        for id in &self.successors {
            if first {
                write!(f, "{id}")?;
                first = false;
            } else {
                write!(f, ", {id}")?;
            }
        }
        writeln!(f, "]")?;

        Ok(())
    }
}
