use std::fmt;
use std::ops::{Add, Mul, Sub};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
/// Create a Doublex from a float literal.
#[macro_export]
macro_rules! doublex {
    ($v:expr) => {
        $crate::Doublex::new($v)
    };
}
/// Create a signed Doublex from a float literal.
#[macro_export]
macro_rules! doublex_signed {
    ($v:expr) => {
        $crate::SignedDoublex::new($v)
    };
}
/// Result type for doublex library operations.
pub type DoublexResult<T> = std::result::Result<T, DoublexError>;
/// Error type for doublex library operations.
#[derive(Debug)]
pub enum DoublexError {
    /// Arithmetic overflow or underflow.
    Overflow(String),
    /// Division or scaling failure.
    InvalidOperation(String),
    /// Generic arithmetic error.
    Arithmetic(String),
}
impl DoublexError {
    /// Create an overflow error.
    pub fn overflow(msg: impl Into<String>) -> Self {
        Self::Overflow(msg.into())
    }
    /// Create an invalid operation error.
    pub fn invalid_operation(msg: impl Into<String>) -> Self {
        Self::InvalidOperation(msg.into())
    }
    /// Create an arithmetic error.
    pub fn arithmetic(msg: impl Into<String>) -> Self {
        Self::Arithmetic(msg.into())
    }
}
impl fmt::Display for DoublexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Overflow(msg) => write!(f, "Overflow: {}", msg),
            Self::InvalidOperation(msg) => write!(f, "Invalid operation: {}", msg),
            Self::Arithmetic(msg) => write!(f, "Arithmetic error: {}", msg),
        }
    }
}
impl std::error::Error for DoublexError {}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Doublex {
    /// Integer part (left of decimal point).
    pub left: u64,
    /// Fractional part (right of decimal point), scaled by 10^9.
    pub right: u64,
}
impl Doublex {
    const SCALE: u128 = 1_000_000_000;
    const SCALE_SQ: u128 = 1_000_000_000_000_000_000;
    const MAX_LEFT: u128 = u64::MAX as u128;
    /// Create from f64.
    pub fn new(v: f64) -> Self {
        let left = v.abs() as u64;
        let right = ((v.abs() - left as f64) * 1_000_000_000.0).round() as u64;
        Self { left, right }
    }
    /// Convert to f64.
    pub fn to_f64(&self) -> f64 {
        self.left as f64 + self.right as f64 / 1_000_000_000.0
    }
    /// Zero value.
    pub fn zero() -> Self {
        Self { left: 0, right: 0 }
    }
    /// One value.
    pub fn one() -> Self {
        Self { left: 1, right: 0 }
    }
    /// Whether this is zero.
    pub fn is_zero(&self) -> bool {
        self.left == 0 && self.right == 0
    }
    /// Saturating add. Caps at u64::MAX for the integer part.
    pub fn add(self, other: Self) -> Self {
        let right_sum = self.right as u128 + other.right as u128;
        let carry = right_sum / Self::SCALE;
        let right = (right_sum % Self::SCALE) as u64;
        let left = (self.left as u128 + other.left as u128 + carry).min(Self::MAX_LEFT) as u64;
        Self { left, right }
    }
    /// Checked add. Returns None on integer-part overflow.
    pub fn checked_add(self, other: Self) -> Option<Self> {
        let right_sum = self.right as u128 + other.right as u128;
        let carry = right_sum / Self::SCALE;
        let right = (right_sum % Self::SCALE) as u64;
        let left = self.left as u128 + other.left as u128 + carry;
        if left > Self::MAX_LEFT { None } else { Some(Self { left: left as u64, right }) }
    }
    /// Saturating subtract. If self < other, returns zero.
    pub fn sub(self, other: Self) -> Self {
        if self.lt(&other) {
            return Self::zero();
        }
        let (left, right) = if self.right >= other.right { (self.left - other.left, self.right - other.right) } else { (self.left - other.left - 1, Self::SCALE as u64 + self.right - other.right) };
        Self { left, right }
    }
    /// Checked subtract. Returns None if self < other.
    pub fn checked_sub(self, other: Self) -> Option<Self> {
        if self.lt(&other) {
            return None;
        }
        let (left, right) = if self.right >= other.right { (self.left - other.left, self.right - other.right) } else { (self.left - other.left - 1, Self::SCALE as u64 + self.right - other.right) };
        Some(Self { left, right })
    }
    /// Saturating multiply. Uses u128 intermediates and caps the integer part.
    pub fn mul(self, other: Self) -> Self {
        let a = self.left as u128 * Self::SCALE + self.right as u128;
        let b = other.left as u128 * Self::SCALE + other.right as u128;
        let product = match a.checked_mul(b) {
            Some(p) => p,
            None => return Self { left: u64::MAX, right: 0 },
        };
        let left = (product / Self::SCALE_SQ).min(Self::MAX_LEFT) as u64;
        let right = ((product / Self::SCALE) % Self::SCALE) as u64;
        Self { left, right }
    }
    /// Checked multiply. Returns None on u128 intermediate overflow or left overflow.
    pub fn checked_mul(self, other: Self) -> Option<Self> {
        let a = self.left as u128 * Self::SCALE + self.right as u128;
        let b = other.left as u128 * Self::SCALE + other.right as u128;
        let product = a.checked_mul(b)?;
        let left = product / Self::SCALE_SQ;
        if left > Self::MAX_LEFT { None } else { Some(Self { left: left as u64, right: ((product / Self::SCALE) % Self::SCALE) as u64 }) }
    }
    /// Saturating scale by a u64 integer.
    pub fn scale(self, k: u64) -> Self {
        let total = self.left as u128 * Self::SCALE + self.right as u128;
        let scaled = match total.checked_mul(k as u128) {
            Some(v) => v,
            None => return Self { left: u64::MAX, right: 0 },
        };
        let left = (scaled / Self::SCALE).min(Self::MAX_LEFT) as u64;
        let right = (scaled % Self::SCALE) as u64;
        Self { left, right }
    }
    /// Checked scale. Returns None on overflow.
    pub fn checked_scale(self, k: u64) -> Option<Self> {
        let total = self.left as u128 * Self::SCALE + self.right as u128;
        let scaled = total.checked_mul(k as u128)?;
        let left = scaled / Self::SCALE;
        if left > Self::MAX_LEFT { None } else { Some(Self { left: left as u64, right: (scaled % Self::SCALE) as u64 }) }
    }
    /// Compare two Doublex.
    pub fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        if self.left != other.left { self.left.cmp(&other.left) } else { self.right.cmp(&other.right) }
    }
    /// Whether self < other.
    pub fn lt(&self, other: &Self) -> bool {
        self.cmp(other) == std::cmp::Ordering::Less
    }
    /// Whether self <= other.
    pub fn le(&self, other: &Self) -> bool {
        self.cmp(other) != std::cmp::Ordering::Greater
    }
    /// Whether self > other.
    pub fn gt(&self, other: &Self) -> bool {
        self.cmp(other) == std::cmp::Ordering::Greater
    }
    /// Whether self >= other.
    pub fn ge(&self, other: &Self) -> bool {
        self.cmp(other) != std::cmp::Ordering::Less
    }
    /// Minimum of two Doublex.
    pub fn min(self, other: Self) -> Self {
        if self.lt(&other) { self } else { other }
    }
    /// Maximum of two Doublex.
    pub fn max(self, other: Self) -> Self {
        if self.gt(&other) { self } else { other }
    }
    /// Absolute value (already positive, returns self).
    pub fn abs(self) -> Self {
        self
    }
    /// Square root (approximated via f64).
    pub fn sqrt(&self) -> Self {
        let v = self.to_f64();
        let r = v.sqrt();
        Self::new(r)
    }
    /// Power by u32 exponent (saturating through repeated mul).
    pub fn pow(self, exp: u32) -> Self {
        let mut result = Self::one();
        for _ in 0..exp {
            result = result.mul(self);
        }
        result
    }
    /// Checked power. Returns None on overflow at any step.
    pub fn checked_pow(self, exp: u32) -> Option<Self> {
        let mut result = Self::one();
        for _ in 0..exp {
            result = result.checked_mul(self)?;
        }
        Some(result)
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
/// Signed version of Doublex with sign flag.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SignedDoublex {
    /// Sign flag (true = negative).
    pub negative: bool,
    /// Magnitude integer part.
    pub left: u64,
    /// Magnitude fractional part, scaled by 10^9.
    pub right: u64,
}
impl SignedDoublex {
    /// Create from f64.
    pub fn new(v: f64) -> Self {
        let negative = v < 0.0;
        let abs = v.abs();
        let left = abs as u64;
        let right = ((abs - left as f64) * 1_000_000_000.0).round() as u64;
        Self { negative, left, right }
    }
    /// Convert to f64.
    pub fn to_f64(&self) -> f64 {
        let mag = self.left as f64 + self.right as f64 / 1_000_000_000.0;
        if self.negative { -mag } else { mag }
    }
    /// Zero value.
    pub fn zero() -> Self {
        Self { negative: false, left: 0, right: 0 }
    }
    /// One value.
    pub fn one() -> Self {
        Self { negative: false, left: 1, right: 0 }
    }
    /// Whether this is zero.
    pub fn is_zero(&self) -> bool {
        self.left == 0 && self.right == 0
    }
    /// Whether this is negative.
    pub fn is_negative(&self) -> bool {
        self.negative && !self.is_zero()
    }
    /// Absolute value.
    pub fn abs(self) -> Self {
        Self { negative: false, left: self.left, right: self.right }
    }
    /// Negate the value.
    pub fn neg(self) -> Self {
        if self.is_zero() { self } else { Self { negative: !self.negative, left: self.left, right: self.right } }
    }
    /// Compare magnitudes of two SignedDoublex.
    fn cmp_magnitude(&self, other: &Self) -> std::cmp::Ordering {
        if self.left != other.left { self.left.cmp(&other.left) } else { self.right.cmp(&other.right) }
    }
    /// Compare two SignedDoublex.
    pub fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let self_neg = self.is_negative();
        let other_neg = other.is_negative();
        if self_neg != other_neg {
            return if self_neg { std::cmp::Ordering::Less } else { std::cmp::Ordering::Greater };
        }
        let mag = self.cmp_magnitude(other);
        if self_neg { mag.reverse() } else { mag }
    }
    /// Whether self < other.
    pub fn lt(&self, other: &Self) -> bool {
        self.cmp(other) == std::cmp::Ordering::Less
    }
    /// Whether self <= other.
    pub fn le(&self, other: &Self) -> bool {
        self.cmp(other) != std::cmp::Ordering::Greater
    }
    /// Whether self > other.
    pub fn gt(&self, other: &Self) -> bool {
        self.cmp(other) == std::cmp::Ordering::Greater
    }
    /// Whether self >= other.
    pub fn ge(&self, other: &Self) -> bool {
        self.cmp(other) != std::cmp::Ordering::Less
    }
    /// Minimum of two SignedDoublex.
    pub fn min(self, other: Self) -> Self {
        if self.lt(&other) { self } else { other }
    }
    /// Maximum of two SignedDoublex.
    pub fn max(self, other: Self) -> Self {
        if self.gt(&other) { self } else { other }
    }
    /// Saturating add.
    pub fn add(self, other: Self) -> Self {
        if self.is_zero() {
            return other;
        }
        if other.is_zero() {
            return self;
        }
        if self.negative == other.negative {
            let mag = Doublex { left: self.left, right: self.right }.add(Doublex { left: other.left, right: other.right });
            Self { negative: self.negative, left: mag.left, right: mag.right }
        } else {
            match self.cmp_magnitude(&other) {
                std::cmp::Ordering::Equal => Self::zero(),
                std::cmp::Ordering::Greater => {
                    let mag = Doublex { left: self.left, right: self.right }.sub(Doublex { left: other.left, right: other.right });
                    Self { negative: self.negative, left: mag.left, right: mag.right }
                }
                std::cmp::Ordering::Less => {
                    let mag = Doublex { left: other.left, right: other.right }.sub(Doublex { left: self.left, right: self.right });
                    Self { negative: other.negative, left: mag.left, right: mag.right }
                }
            }
        }
    }
    /// Saturating subtract.
    pub fn sub(self, other: Self) -> Self {
        self.add(other.neg())
    }
    /// Saturating multiply.
    pub fn mul(self, other: Self) -> Self {
        let mag = Doublex { left: self.left, right: self.right }.mul(Doublex { left: other.left, right: other.right });
        Self { negative: (self.is_negative() ^ other.is_negative()) && !(mag.left == 0 && mag.right == 0), left: mag.left, right: mag.right }
    }
    /// Saturating scale by a u64 integer.
    pub fn scale(self, k: u64) -> Self {
        let mag = Doublex { left: self.left, right: self.right }.scale(k);
        Self { negative: self.negative, left: mag.left, right: mag.right }
    }
    /// Power by u32 exponent.
    pub fn pow(self, exp: u32) -> Self {
        if exp == 0 {
            return Self::one();
        }
        let negative = self.negative && (exp % 2 == 1);
        let mag = Doublex { left: self.left, right: self.right }.pow(exp);
        Self { negative, left: mag.left, right: mag.right }
    }
    /// Square root (f64 approximation).
    pub fn sqrt(&self) -> Self {
        let v = self.to_f64();
        Self::new(v.sqrt())
    }
}
impl Add for SignedDoublex {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        self.add(other)
    }
}
impl Sub for SignedDoublex {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        self.sub(other)
    }
}
impl Mul for SignedDoublex {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        self.mul(other)
    }
}
/// Atomic wrapper around Doublex.
pub struct AtomicDoublex {
    locked: AtomicBool,
    left: AtomicU64,
    right: AtomicU64,
}
impl AtomicDoublex {
    /// Create a new AtomicDoublex.
    pub fn new(v: Doublex) -> Self {
        Self { locked: AtomicBool::new(false), left: AtomicU64::new(v.left), right: AtomicU64::new(v.right) }
    }
    fn acquire(&self) {
        while self.locked.compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed).is_err() {
            std::hint::spin_loop();
        }
    }
    fn release(&self) {
        self.locked.store(false, Ordering::Release);
    }
    fn load_unlocked(&self) -> Doublex {
        Doublex { left: self.left.load(Ordering::Relaxed), right: self.right.load(Ordering::Relaxed) }
    }
    fn store_unlocked(&self, v: Doublex) {
        self.left.store(v.left, Ordering::Relaxed);
        self.right.store(v.right, Ordering::Relaxed);
    }
    /// Load the current value.
    pub fn load(&self, _order: Ordering) -> Doublex {
        self.acquire();
        let v = self.load_unlocked();
        self.release();
        v
    }
    /// Store a new value.
    pub fn store(&self, v: Doublex, _order: Ordering) {
        self.acquire();
        self.store_unlocked(v);
        self.release();
    }
    /// Swap with a new value, returning the previous one.
    pub fn swap(&self, v: Doublex, _order: Ordering) -> Doublex {
        self.acquire();
        let prev = self.load_unlocked();
        self.store_unlocked(v);
        self.release();
        prev
    }
    /// Compare and exchange.
    pub fn compare_exchange(&self, current: Doublex, new: Doublex, _success: Ordering, _failure: Ordering) -> Result<Doublex, Doublex> {
        self.acquire();
        let prev = self.load_unlocked();
        let result = if prev == current {
            self.store_unlocked(new);
            Ok(prev)
        } else {
            Err(prev)
        };
        self.release();
        result
    }
    /// Atomic fetch-add, returning the previous value.
    pub fn fetch_add(&self, v: Doublex, order: Ordering) -> Doublex {
        self.fetch_update(|cur| Some(cur.add(v)), order, order).expect("fetch_add closure always returns Some")
    }
    /// Atomic fetch-sub, returning the previous value.
    pub fn fetch_sub(&self, v: Doublex, order: Ordering) -> Doublex {
        self.fetch_update(|cur| Some(cur.sub(v)), order, order).expect("fetch_sub closure always returns Some")
    }
    /// Atomic fetch-mul, returning the previous value.
    pub fn fetch_mul(&self, v: Doublex, order: Ordering) -> Doublex {
        self.fetch_update(|cur| Some(cur.mul(v)), order, order).expect("fetch_mul closure always returns Some")
    }
    /// Generic update.
    pub fn fetch_update<F>(&self, mut f: F, _set_order: Ordering, _fetch_order: Ordering) -> Result<Doublex, Doublex>
    where
        F: FnMut(Doublex) -> Option<Doublex>,
    {
        self.acquire();
        let prev = self.load_unlocked();
        let result = match f(prev) {
            Some(new) => {
                self.store_unlocked(new);
                Ok(prev)
            }
            None => Err(prev),
        };
        self.release();
        result
    }
}
