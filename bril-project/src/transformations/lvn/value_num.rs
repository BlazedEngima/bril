use std::{
    fmt::{Display, Formatter, Result},
    ops::{Add, AddAssign, Deref, DerefMut, Sub},
};

#[repr(transparent)]
#[derive(Debug, Default, Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ValueNumber(pub u32);

impl Deref for ValueNumber {
    type Target = u32;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for ValueNumber {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl From<u32> for ValueNumber {
    fn from(value: u32) -> Self {
        Self(value)
    }
}

impl From<ValueNumber> for u32 {
    fn from(value: ValueNumber) -> Self {
        value.0
    }
}

impl Display for ValueNumber {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "{}", self.0)
    }
}

impl AddAssign<u32> for ValueNumber {
    fn add_assign(&mut self, rhs: u32) {
        self.0 += rhs;
    }
}

impl Add<u32> for ValueNumber {
    type Output = Self;

    fn add(self, rhs: u32) -> Self::Output {
        Self(self.0 + rhs)
    }
}

impl Sub<u32> for ValueNumber {
    type Output = Self;

    fn sub(self, rhs: u32) -> Self::Output {
        Self(self.0 - rhs)
    }
}
