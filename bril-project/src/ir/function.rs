use bril_rs::{Argument, Code, Function, Instruction, Position, Type};

use ahash::HashMap;
use std::fmt::{Debug, Display, Formatter, Result};

use crate::ir::{BasicBlock, BlockId, Label};

#[derive(Default, Clone)]
pub struct FunctionCFG {
    name: String,
    blocks: Vec<BasicBlock>,
    args: Vec<Argument>,
    return_type: Option<Type>,
    block_id_to_label: HashMap<BlockId, Label>,
    pos: Option<Position>,
}

impl FunctionCFG {
    #[must_use]
    pub fn new(
        name: String,
        args: Vec<Argument>,
        return_type: Option<Type>,
        pos: Option<Position>,
    ) -> Self {
        Self {
            name,
            blocks: Vec::default(),
            args,
            return_type,
            block_id_to_label: HashMap::default(),
            pos,
        }
    }

    pub fn insert_block_id(&mut self, id: BlockId, name: Label) {
        self.block_id_to_label.insert(id, name);
    }

    pub fn insert_block(&mut self, block: BasicBlock) {
        self.blocks.push(block);
    }

    #[must_use]
    pub fn get_block(&self, id: BlockId) -> Option<&BasicBlock> {
        self.blocks.get(id.index())
    }

    #[must_use]
    pub const fn get_label_map(&self) -> &HashMap<BlockId, Label> {
        &self.block_id_to_label
    }

    #[must_use]
    pub fn get_label(&self, id: &BlockId) -> Option<&Label> {
        self.block_id_to_label.get(id)
    }

    #[must_use]
    pub fn has_id(&self, id: &BlockId) -> bool {
        self.block_id_to_label.contains_key(id)
    }

    #[must_use]
    pub const fn len(&self) -> usize {
        self.blocks.len()
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.blocks.is_empty()
    }

    #[must_use]
    pub fn get_blocks(&self) -> &[BasicBlock] {
        &self.blocks
    }

    pub fn get_blocks_mut(&mut self) -> &mut [BasicBlock] {
        &mut self.blocks
    }

    pub fn build_edges(&mut self, label_to_block_id: &HashMap<String, BlockId>) {
        let num_blocks = self.blocks.len();
        for (idx, block) in self.blocks.iter_mut().enumerate() {
            let successors = Self::compute_successors(idx, num_blocks, block, label_to_block_id);
            block.set_successor(successors);
        }

        self.compute_predecessors();
    }

    fn compute_predecessors(&mut self) {
        // Clear previous predecessors
        for block in &mut self.blocks {
            block.clear_predecessor();
        }

        for i in 0..self.blocks.len() {
            let successors = self.blocks[i].get_successors().to_vec();

            for successor in successors {
                self.blocks[successor.index()].insert_predecessor(i);
            }
        }
    }

    fn compute_successors(
        idx: usize,
        num_blocks: usize,
        block: &BasicBlock,
        label_to_block_id: &HashMap<String, BlockId>,
    ) -> Vec<BlockId> {
        let last_instr = block
            .get_instrs()
            .last()
            .expect("Instruction vector in Block should not be empty");

        // Extract successors from last instruction in basic block
        match last_instr {
            // Not sure if a Value instruction will ever be a terminating instruction in a basic
            // block or why theres a labels field in Instruction. Will leave it here for now
            // until I find enough reason to justify removing it.
            //
            // EDIT: Removed Instruction::Value as it shouldn't be a terminating instruction for
            // a basic block unless it's arbritarily the last instruction in the block.
            // Labels are any name associated with the instruction so a branch effect and assign value
            // instruction will both have labels.
            Instruction::Effect { labels, .. } => labels
                .iter()
                .map(|label| {
                    label_to_block_id
                        .get(label)
                        .copied()
                        .expect("No label found in label to block id map")
                })
                .collect(),
            // If the instruction is not the last instruction in the program, add successor edge of the
            // next instruction in the CFG
            _ if idx + 1 < num_blocks => vec![BlockId(idx + 1)],
            _ => vec![],
        }
    }
}

/// Full debugging information of Function
impl Debug for FunctionCFG {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        for (id, block) in self.blocks.iter().enumerate() {
            match self.block_id_to_label.get(&id.into()) {
                Some(label) => writeln!(f, "BB{id} ({label}):")?,
                None => writeln!(f, "BB{id}:")?,
            }
            writeln!(f, "{block}")?;
        }
        Ok(())
    }
}

/// Graphviz representation of Function for visualization
impl Display for FunctionCFG {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        writeln!(f, "digraph {} {{", self.name)?;
        writeln!(f, "    node [shape=box];")?;
        writeln!(f)?;

        // nodes
        for (id, block) in self.blocks.iter().enumerate() {
            if let Some(label) = self.block_id_to_label.get(&id.into()) {
                write!(f, "    {label} [label=\"")?;
            } else {
                write!(f, "    BB{id} [label=\"")?;
            }

            for instr in block.get_instrs() {
                write!(f, "{instr}\\l")?;
            }

            writeln!(f, "\"];")?;
        }

        // edges
        for (id, block) in self.blocks.iter().enumerate() {
            for succ in block.get_successors() {
                // Print the current block
                if let Some(label) = self.block_id_to_label.get(&id.into()) {
                    write!(f, "    {label} -> ")?;
                } else {
                    write!(f, "    BB{id} -> ")?;
                }

                // Print the successors
                if let Some(label) = self.block_id_to_label.get(succ) {
                    writeln!(f, "{label};")?;
                } else {
                    writeln!(f, "BB{succ};")?;
                }
            }
        }

        writeln!(f, "}}")?;
        Ok(())
    }
}

impl From<FunctionCFG> for Function {
    fn from(mut cfg: FunctionCFG) -> Self {
        let mut instrs = Vec::new();

        // Iterate through all basic blocks
        for (id, block) in cfg.blocks.into_iter().enumerate() {
            // 1. If this block has a label in the map, push a Code::Label
            if let Some(label) = cfg.block_id_to_label.remove(&id.into()) {
                instrs.push(Code::Label {
                    label: label.name,
                    pos: label.position,
                });
            }

            // 2. Push all instructions within the block as Code::Instruction
            for instr in block.into_instrs() {
                instrs.push(Code::Instruction(instr));
            }
        }

        // Reconstruct the library's Function struct
        Self {
            args: cfg.args,
            instrs,
            name: cfg.name,
            pos: cfg.pos,
            return_type: cfg.return_type,
        }
    }
}
