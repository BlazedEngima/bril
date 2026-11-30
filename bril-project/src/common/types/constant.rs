use std::fmt::{Debug, Display, Formatter, Result};

use bril_rs::Type;

#[repr(transparent)]
#[derive(Debug, Clone, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct ConstantValue {
    pub value: ConstantType,
}

impl Display for ConstantValue {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "{}", self.value)
    }
}

impl ConstantValue {
    #[must_use]
    pub const fn ty(&self) -> Type {
        self.value.ty()
    }
}

// TODO: add support for float, pointer, and any types
#[derive(Debug, Clone, Hash, PartialEq, Eq, Ord, PartialOrd)]
pub enum ConstantType {
    Int(i64),
    Bool(bool),
    Float(u64),
    Char(char),
}

pub trait ExtractConstant: Sized + Copy {
    fn extract(value: &ConstantType) -> Option<Self>;
}

impl Display for ConstantType {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::Int(v) => write!(f, "{v}"),
            Self::Bool(v) => write!(f, "{v}"),
            Self::Float(v) => write!(f, "{}", f64::from_bits(*v)),
            Self::Char(v) => write!(f, "'{v}'"),
        }
    }
}

impl ExtractConstant for i64 {
    fn extract(value: &ConstantType) -> Option<Self> {
        match value {
            ConstantType::Int(value) => Some(*value),
            _ => None,
        }
    }
}

impl ExtractConstant for bool {
    fn extract(value: &ConstantType) -> Option<Self> {
        match value {
            ConstantType::Bool(value) => Some(*value),
            _ => None,
        }
    }
}

impl ExtractConstant for char {
    fn extract(value: &ConstantType) -> Option<Self> {
        match value {
            ConstantType::Char(value) => Some(*value),
            _ => None,
        }
    }
}

impl ConstantType {
    #[must_use]
    pub const fn ty(&self) -> Type {
        match self {
            ConstantType::Int(_) => Type::Int,
            ConstantType::Bool(_) => Type::Bool,
            ConstantType::Float(_) => Type::Float,
            ConstantType::Char(_) => Type::Char,
        }
    }
}
