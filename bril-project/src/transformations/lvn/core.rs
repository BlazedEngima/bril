use bril_rs::{ConstOps, Instruction, Literal, Position, ValueOps};

use crate::{
    common::{
        ops::FoldOperations,
        types::{ConstantType, ConstantValue, ExtractConstant},
    },
    ir::{BasicBlock, ProgramCFG},
    transformations::lvn::{Expression, LVNTable, ValueNumber},
};

pub struct LocalValueNumbering;

impl LocalValueNumbering {
    pub fn run(program: &mut ProgramCFG) {
        for function in program.get_functions_mut() {
            for basic_block in function.get_blocks_mut() {
                Self::process_block(basic_block);
            }
        }
    }

    fn process_block(block: &mut BasicBlock) {
        let mut table = LVNTable::new();

        for instr in block.get_instrs_mut() {
            Self::process_instruction(instr, &mut table);
        }
    }

    fn process_instruction(instr: &mut Instruction, table: &mut LVNTable) {
        match instr {
            Instruction::Constant { .. } => {
                Self::process_constant(instr, table);
            }

            Instruction::Value { .. } => {
                Self::process_value(instr, table);
            }

            Instruction::Effect { .. } => {
                Self::process_effect(instr, table);
            }
        }
    }

    fn process_constant(instr: &mut Instruction, table: &mut LVNTable) {
        let Instruction::Constant { dest, value, .. } = instr else {
            unreachable!()
        };

        let key = ConstantValue {
            value: Self::literal_to_constant(value),
        };

        let vn = table.get_or_create_vn_from_constant(key);
        table.assign_vn_to_variable(dest.clone(), vn);
    }

    fn process_value(instr: &mut Instruction, table: &mut LVNTable) {
        let Instruction::Value {
            op,
            dest,
            args,
            op_type,
            pos,
            ..
        } = instr
        else {
            unreachable!()
        };

        // Resolve operand value numbers.
        let mut arg_vns: Vec<ValueNumber> = args
            .iter()
            .map(|arg| table.get_or_create_vn_from_variable(arg))
            .collect();

        // Canonicalize operands using their representative variables.
        Self::rewrite_operands(args, &arg_vns, table);

        if *op == ValueOps::Id {
            Self::process_id(instr, table);
            return;
        }

        // Operations outside LVN's scope just get a value number.
        if !Self::is_lvn_eligible(*op) {
            Self::assign_fresh_value_number(table, dest);
            return;
        }

        // Attempt constant folding.
        if let Some(folded_constant) = Self::fold(*op, &arg_vns, table) {
            let vn = table.get_or_create_vn_from_constant(folded_constant.clone());
            *instr = Self::create_const_instruction(table, vn, &folded_constant, dest, pos.clone());
            return;
        }

        // Common subexpression elimination.
        Self::sort_expression_args(*op, &mut arg_vns);

        let expression = Expression {
            op: *op,
            args: arg_vns,
            op_type: op_type.clone(),
        };

        if let Some(existing_vn) = table.get_vn_from_expression(&expression) {
            Self::rewrite_cse_instruction(instr, existing_vn, table);
        } else {
            let vn = Self::assign_fresh_value_number(table, dest);
            table.insert_expression(expression, vn);
        }
    }

    fn process_effect(instr: &mut Instruction, table: &LVNTable) {
        let Instruction::Effect { args, .. } = instr else {
            unreachable!()
        };

        for arg in args.iter_mut() {
            if let Some(vn) = table.get_vn_from_variable(arg)
                && let Some(var) = table.get_repr_variable_from_vn(vn)
            {
                var.clone_into(arg);
            }
        }
    }

    // Value Number based optimizations
    fn fold_self_comparison(op: ValueOps, value_numbers: &[ValueNumber]) -> Option<ConstantValue> {
        let [lhs, rhs] = value_numbers else {
            return None;
        };

        if lhs != rhs {
            return None;
        }

        let result = match op {
            ValueOps::Eq | ValueOps::Le | ValueOps::Ge => true,
            ValueOps::Lt | ValueOps::Gt => false,
            _ => return None,
        };

        Some(ConstantValue {
            value: ConstantType::Bool(result),
        })
    }

    fn fold_boolean_identity(
        op: ValueOps,
        operands: &[Option<&ConstantValue>],
    ) -> Option<ConstantValue> {
        let [lhs, rhs] = operands else {
            return None;
        };

        let lhs = lhs.and_then(|v| bool::extract(&v.value));
        let rhs = rhs.and_then(|v| bool::extract(&v.value));

        let result = match op {
            ValueOps::And => match (lhs, rhs) {
                (Some(false), _) | (_, Some(false)) => Some(false),
                (Some(true), _) => rhs,
                (_, Some(true)) => lhs,
                _ => None,
            },

            ValueOps::Or => match (lhs, rhs) {
                (Some(true), _) | (_, Some(true)) => Some(true),
                (Some(false), _) => rhs,
                (_, Some(false)) => lhs,
                _ => None,
            },

            _ => return None,
        }?;

        Some(ConstantValue {
            value: ConstantType::Bool(result),
        })
    }

    // TODO: Can Probably fuse boolean identity and constant folding into one in FoldOperations.
    // Will require a refactoring
    fn fold(
        op: ValueOps,
        value_numbers: &[ValueNumber],
        constants: &LVNTable,
    ) -> Option<ConstantValue> {
        // Value number based self comparison optimization
        if let Some(result) = Self::fold_self_comparison(op, value_numbers) {
            return Some(result);
        }

        let operands: Vec<Option<&ConstantValue>> = value_numbers
            .iter()
            .map(|vn| constants.get_constant_from_vn(*vn))
            .collect();

        // Boolean identity and absorbing element optimization
        if let Some(result) = Self::fold_boolean_identity(op, &operands) {
            return Some(result);
        }

        // Constant Folding
        let operands: Vec<&ConstantValue> = operands.into_iter().collect::<Option<_>>()?;
        FoldOperations::arithmetic(op, &operands).or_else(|| FoldOperations::logical(op, &operands))
    }

    fn process_id(instr: &mut Instruction, table: &mut LVNTable) {
        let Instruction::Value {
            dest, args, pos, ..
        } = instr
        else {
            unreachable!()
        };

        let source_vn = table.get_or_create_vn_from_variable(&args[0]);

        if let Some(constant) = table.get_constant_from_vn(source_vn).cloned() {
            *instr = Self::create_const_instruction(table, source_vn, &constant, dest, pos.clone());
            return;
        }

        table.assign_vn_to_variable(dest.clone(), source_vn);
    }

    fn rewrite_cse_instruction(
        instr: &mut Instruction,
        existing_vn: ValueNumber,
        table: &mut LVNTable,
    ) {
        let Instruction::Value {
            op,
            dest,
            args,
            funcs,
            labels,
            ..
        } = instr
        else {
            unreachable!()
        };

        // Reduce the operation to an Id operation if another variable holds its result.
        if let Some(var) = table.get_variable_from_vn_except(existing_vn, dest) {
            *op = ValueOps::Id;

            args.clear();
            args.push(var.to_owned());

            funcs.clear();
            labels.clear();
        }

        table.assign_vn_to_variable(dest.clone(), existing_vn);
    }

    fn rewrite_operands(args: &mut [String], value_numbers: &[ValueNumber], table: &LVNTable) {
        for (arg, &vn) in args.iter_mut().zip(value_numbers) {
            if let Some(variable) = table.get_repr_variable_from_vn(vn) {
                variable.clone_into(arg);
            }
        }
    }

    const fn is_lvn_eligible(op: ValueOps) -> bool {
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
        )
    }

    fn sort_expression_args(op: ValueOps, args: &mut [ValueNumber]) {
        if Self::is_commutative(op) {
            args.sort_unstable();
        }
    }

    const fn is_commutative(op: ValueOps) -> bool {
        matches!(
            op,
            ValueOps::Add | ValueOps::Mul | ValueOps::Eq | ValueOps::And | ValueOps::Or
        )
    }

    fn create_const_instruction(
        table: &mut LVNTable,
        vn: impl Into<ValueNumber>,
        constant_key: &ConstantValue,
        dest: &str,
        pos: Option<Position>,
    ) -> Instruction {
        table.assign_vn_to_variable(dest.to_owned(), vn.into());

        Instruction::Constant {
            dest: dest.to_owned(),
            op: ConstOps::Const,
            const_type: constant_key.ty(),
            value: Self::constant_to_literal(&constant_key.value),
            pos,
        }
    }

    const fn literal_to_constant(literal: &Literal) -> ConstantType {
        match literal {
            Literal::Int(i) => ConstantType::Int(*i),
            Literal::Bool(b) => ConstantType::Bool(*b),
            Literal::Float(f) => ConstantType::Float(f.to_bits()),
            Literal::Char(c) => ConstantType::Char(*c),
        }
    }

    const fn constant_to_literal(value: &ConstantType) -> Literal {
        match value {
            ConstantType::Int(value) => Literal::Int(*value),
            ConstantType::Bool(bool) => Literal::Bool(*bool),
            ConstantType::Float(bits) => Literal::Float(f64::from_bits(*bits)),
            ConstantType::Char(char) => Literal::Char(*char),
        }
    }

    fn assign_fresh_value_number(table: &mut LVNTable, dest: &str) -> ValueNumber {
        let vn = table.fresh_value_number();
        table.assign_vn_to_variable(dest.to_owned(), vn);
        vn
    }
}
