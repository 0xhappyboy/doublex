use std::ops::{Add, Mul, Sub};
#[macro_export]
macro_rules! doublex {
    ($v:expr) => {
        Doublex::new($v)
    };
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Doublex {
    /// Integer part (left of decimal point).
    pub left: u64,
    /// Fractional part (right of decimal point), scaled by 10^9.
    pub right: u64,
}
impl Doublex {
    pub fn new(v: f64) -> Self {
        let left = v.abs() as u64;
        let right = ((v.abs() - left as f64) * 1_000_000_000.0).round() as u64;
        Self { left, right }
    }
    pub fn to_f64(&self) -> f64 {
        self.left as f64 + self.right as f64 / 1_000_000_000.0
    }
    pub fn zero() -> Self {
        Self { left: 0, right: 0 }
    }
    pub fn one() -> Self {
        Self { left: 1, right: 0 }
    }
    pub fn is_zero(&self) -> bool {
        self.left == 0 && self.right == 0
    }
    pub fn add(self, other: Self) -> Self {
        let right_sum = self.right + other.right;
        let carry = right_sum / 1_000_000_000;
        let right = right_sum % 1_000_000_000;
        let left = self.left + other.left + carry;
        Self { left, right }
    }
    pub fn sub(self, other: Self) -> Self {
        let (left, right) = if self.right >= other.right {
            (self.left - other.left, self.right - other.right)
        } else {
            (
                self.left - other.left - 1,
                1_000_000_000 + self.right - other.right,
            )
        };
        Self { left, right }
    }
    pub fn mul(self, other: Self) -> Self {
        let a = self.left as u128 * 1_000_000_000 + self.right as u128;
        let b = other.left as u128 * 1_000_000_000 + other.right as u128;
        let product = a * b;
        let left = (product / 1_000_000_000_000_000_000) as u64;
        let right = ((product / 1_000_000_000) % 1_000_000_000) as u64;
        Self { left, right }
    }
    pub fn scale(self, k: u64) -> Self {
        let total = (self.left as u128 * 1_000_000_000 + self.right as u128) * k as u128;
        let left = (total / 1_000_000_000) as u64;
        let right = (total % 1_000_000_000) as u64;
        Self { left, right }
    }
    pub fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        if self.left != other.left {
            self.left.cmp(&other.left)
        } else {
            self.right.cmp(&other.right)
        }
    }
    pub fn lt(&self, other: &Self) -> bool {
        self.cmp(other) == std::cmp::Ordering::Less
    }
    pub fn le(&self, other: &Self) -> bool {
        self.cmp(other) != std::cmp::Ordering::Greater
    }
    pub fn gt(&self, other: &Self) -> bool {
        self.cmp(other) == std::cmp::Ordering::Greater
    }
    pub fn ge(&self, other: &Self) -> bool {
        self.cmp(other) != std::cmp::Ordering::Less
    }
    pub fn min(self, other: Self) -> Self {
        if self.lt(&other) { self } else { other }
    }
    pub fn max(self, other: Self) -> Self {
        if self.gt(&other) { self } else { other }
    }
    pub fn abs(self) -> Self {
        self
    }
    pub fn sqrt(&self) -> Self {
        let v = self.to_f64();
        let r = v.sqrt();
        Self::new(r)
    }
    pub fn pow(self, exp: u32) -> Self {
        let mut result = Self::one();
        for _ in 0..exp {
            result = result.mul(self);
        }
        result
    }
}
impl Add for Doublex {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        self.add(other)
    }
}
impl Sub for Doublex {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        self.sub(other)
    }
}
impl Mul for Doublex {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        self.mul(other)
    }
}
