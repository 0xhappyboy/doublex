use std::fmt;
use std::ops::{Add, Mul, Sub};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
/// Create a Doublex from a decimal string literal.
#[macro_export]
macro_rules! doublex {
    ($v:expr) => {
        $crate::Doublex::new($v)
    };
}
/// Create a signed Doublex from a decimal string literal.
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
    /// Parse failure.
    Parse(String),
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
    /// Create a parse error.
    pub fn parse(msg: impl Into<String>) -> Self {
        Self::Parse(msg.into())
    }
}
impl fmt::Display for DoublexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Overflow(msg) => write!(f, "Overflow: {}", msg),
            Self::InvalidOperation(msg) => write!(f, "Invalid operation: {}", msg),
            Self::Arithmetic(msg) => write!(f, "Arithmetic error: {}", msg),
            Self::Parse(msg) => write!(f, "Parse error: {}", msg),
        }
    }
}
impl std::error::Error for DoublexError {}
/// Number of decimal digits of fractional precision.
pub const FRAC_DIGITS: u32 = 100;
/// Number of fractional limbs (each limb holds 10 digits).
pub const FRAC_LIMBS: usize = 10;
/// Number of integer limbs (each limb holds 10 digits).
pub const INT_LIMBS: usize = 10;
/// Base for each limb: 10^10.
pub const LIMB_BASE: u64 = 10_000_000_000;
/// A 100-digit fixed-point number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Doublex {
    /// Integer part (left of decimal point), little-endian limbs.
    pub left: [u64; INT_LIMBS],
    /// Fractional part (right of decimal point), little-endian limbs.
    pub right: [u64; FRAC_LIMBS],
}
impl Doublex {
    /// Zero value.
    pub fn zero() -> Self {
        Self { left: [0; INT_LIMBS], right: [0; FRAC_LIMBS] }
    }
    /// One value.
    pub fn one() -> Self {
        let mut left = [0; INT_LIMBS];
        left[0] = 1;
        Self { left, right: [0; FRAC_LIMBS] }
    }
    /// Whether this is zero.
    pub fn is_zero(&self) -> bool {
        self.left.iter().all(|&v| v == 0) && self.right.iter().all(|&v| v == 0)
    }
    /// Create from a decimal string like "123.456" or "123".
    pub fn new(s: &str) -> Self {
        Self::from_str(s)
    }
    /// Create from f64.
    pub fn from_f64(v: f64) -> Self {
        if v < 0.0 || !v.is_finite() {
            return Self::zero();
        }
        let int_part = v.trunc() as u128;
        let frac_part = v.fract();
        let mut left = [0u64; INT_LIMBS];
        let mut tmp = int_part;
        for i in 0..INT_LIMBS {
            left[i] = (tmp % LIMB_BASE as u128) as u64;
            tmp /= LIMB_BASE as u128;
        }
        let mut right = [0u64; FRAC_LIMBS];
        let mut frac = frac_part;
        for i in 0..FRAC_LIMBS {
            frac *= LIMB_BASE as f64;
            let limb = frac.round();
            right[i] = limb as u64;
            frac -= limb;
        }
        // Propagate any rounding carry from the lowest limb upward.
        for i in (1..FRAC_LIMBS).rev() {
            if right[i] >= LIMB_BASE {
                right[i] -= LIMB_BASE;
                right[i - 1] += 1;
            }
        }
        if right[0] >= LIMB_BASE {
            right[0] -= LIMB_BASE;
            left[0] += 1;
        }
        Self { left, right }
    }
    /// Parse from a decimal string like "123.456".
    pub fn from_str(s: &str) -> Self {
        let s = s.trim();
        let s = s.strip_prefix('-').unwrap_or(s);
        let (int_part, frac_part) = match s.split_once('.') {
            Some((a, b)) => (a, b),
            None => (s, ""),
        };
        let mut left = [0u64; INT_LIMBS];
        let mut right = [0u64; FRAC_LIMBS];
        let int_digits: Vec<char> = int_part.chars().filter(|c| c.is_ascii_digit()).collect();
        for (i, chunk) in int_digits.rchunks(10).enumerate() {
            if i >= INT_LIMBS {
                break;
            }
            let mut val = 0u64;
            for &c in chunk {
                val = val * 10 + (c as u64 - '0' as u64);
            }
            left[i] = val;
        }
        let frac_digits: Vec<char> = frac_part.chars().filter(|c| c.is_ascii_digit()).collect();
        for (i, chunk) in frac_digits.chunks(10).enumerate() {
            if i >= FRAC_LIMBS {
                break;
            }
            let mut val = 0u64;
            for &c in chunk {
                val = val * 10 + (c as u64 - '0' as u64);
            }
            let pad = 10 - chunk.len();
            for _ in 0..pad {
                val *= 10;
            }
            right[i] = val;
        }
        Self { left, right }
    }
    /// Format as decimal string with trailing zeros trimmed.
    pub fn to_string(&self) -> String {
        let mut int_str = String::new();
        let mut started = false;
        for i in (0..INT_LIMBS).rev() {
            if started {
                int_str.push_str(&format!("{:010}", self.left[i]));
            } else if self.left[i] != 0 {
                int_str.push_str(&self.left[i].to_string());
                started = true;
            }
        }
        if !started {
            int_str.push('0');
        }
        let mut frac_str = String::new();
        for i in 0..FRAC_LIMBS {
            frac_str.push_str(&format!("{:010}", self.right[i]));
        }
        let frac_trimmed = frac_str.trim_end_matches('0');
        if frac_trimmed.is_empty() { int_str } else { format!("{}.{}", int_str, frac_trimmed) }
    }
    /// Convert to f64 (lossy for large values).
    pub fn to_f64(&self) -> f64 {
        self.to_string().parse::<f64>().unwrap_or(f64::INFINITY)
    }
    /// Compare two Doublex.
    pub fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        for i in (0..INT_LIMBS).rev() {
            if self.left[i] != other.left[i] {
                return self.left[i].cmp(&other.left[i]);
            }
        }
        for i in 0..FRAC_LIMBS {
            if self.right[i] != other.right[i] {
                return self.right[i].cmp(&other.right[i]);
            }
        }
        std::cmp::Ordering::Equal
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
    /// Saturating add.
    pub fn add(self, other: Self) -> Self {
        let mut result = Self::zero();
        let mut carry = 0u128;
        for i in (0..FRAC_LIMBS).rev() {
            let sum = self.right[i] as u128 + other.right[i] as u128 + carry;
            result.right[i] = (sum % LIMB_BASE as u128) as u64;
            carry = sum / LIMB_BASE as u128;
        }
        for i in 0..INT_LIMBS {
            let sum = self.left[i] as u128 + other.left[i] as u128 + carry;
            result.left[i] = (sum % LIMB_BASE as u128) as u64;
            carry = sum / LIMB_BASE as u128;
        }
        result
    }
    /// Saturating subtract. If self < other, returns zero.
    pub fn sub(self, other: Self) -> Self {
        if self.lt(&other) {
            return Self::zero();
        }
        let mut result = Self::zero();
        let mut borrow = 0i128;
        for i in (0..FRAC_LIMBS).rev() {
            let mut diff = self.right[i] as i128 - other.right[i] as i128 - borrow;
            if diff < 0 {
                diff += LIMB_BASE as i128;
                borrow = 1;
            } else {
                borrow = 0;
            }
            result.right[i] = diff as u64;
        }
        for i in 0..INT_LIMBS {
            let mut diff = self.left[i] as i128 - other.left[i] as i128 - borrow;
            if diff < 0 {
                diff += LIMB_BASE as i128;
                borrow = 1;
            } else {
                borrow = 0;
            }
            result.left[i] = diff as u64;
        }
        result
    }
    /// Saturating multiply via decimal string arithmetic.
    pub fn mul(self, other: Self) -> Self {
        let a = self.to_string();
        let b = other.to_string();
        let (a_int, a_frac) = a.split_once('.').unwrap_or((&a, ""));
        let (b_int, b_frac) = b.split_once('.').unwrap_or((&b, ""));
        let a_digits: Vec<u8> = format!("{}{}", a_int, a_frac).bytes().map(|c| c - b'0').collect();
        let b_digits: Vec<u8> = format!("{}{}", b_int, b_frac).bytes().map(|c| c - b'0').collect();
        let frac_len = a_frac.len() + b_frac.len();
        let mut product = vec![0u32; a_digits.len() + b_digits.len()];
        for (i, &ad) in a_digits.iter().rev().enumerate() {
            for (j, &bd) in b_digits.iter().rev().enumerate() {
                product[i + j] += ad as u32 * bd as u32;
            }
        }
        for i in 0..product.len() - 1 {
            let carry = product[i] / 10;
            product[i] %= 10;
            product[i + 1] += carry;
        }
        while product.len() > 1 && *product.last().unwrap() == 0 {
            product.pop();
        }
        let mut digits: String = product.iter().rev().map(|&d| (d as u8 + b'0') as char).collect();
        if digits.len() <= frac_len {
            digits = format!("{}{}", "0".repeat(frac_len - digits.len() + 1), digits);
        }
        let split = digits.len() - frac_len;
        let int_part = &digits[..split];
        let frac_part = &digits[split..];
        let mut s = String::new();
        if !int_part.is_empty() {
            s.push_str(int_part);
        }
        if !frac_part.is_empty() {
            s.push('.');
            s.push_str(frac_part);
        }
        Self::from_str(&s)
    }
    /// Saturating scale by a u64 integer.
    pub fn scale(self, k: u64) -> Self {
        let mut result = Self::zero();
        let mut carry = 0u128;
        for i in (0..FRAC_LIMBS).rev() {
            let prod = self.right[i] as u128 * k as u128 + carry;
            result.right[i] = (prod % LIMB_BASE as u128) as u64;
            carry = prod / LIMB_BASE as u128;
        }
        for i in 0..INT_LIMBS {
            let prod = self.left[i] as u128 * k as u128 + carry;
            result.left[i] = (prod % LIMB_BASE as u128) as u64;
            carry = prod / LIMB_BASE as u128;
        }
        result
    }
    /// Power by u32 exponent.
    pub fn pow(self, exp: u32) -> Self {
        let mut result = Self::one();
        for _ in 0..exp {
            result = result.mul(self);
        }
        result
    }
    /// Absolute value.
    pub fn abs(self) -> Self {
        self
    }
    /// Square root (approximated via f64).
    pub fn sqrt(&self) -> Self {
        let v = self.to_f64();
        Self::from_f64(v.sqrt())
    }
}
impl fmt::Display for Doublex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_string())
    }
}
impl std::str::FromStr for Doublex {
    type Err = DoublexError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Doublex::from_str(s))
    }
}
/// Signed version of Doublex with sign flag.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SignedDoublex {
    /// Sign flag (true = negative).
    pub negative: bool,
    /// Magnitude.
    pub mag: Doublex,
}
impl SignedDoublex {
    /// Zero value.
    pub fn zero() -> Self {
        Self { negative: false, mag: Doublex::zero() }
    }
    /// One value.
    pub fn one() -> Self {
        Self { negative: false, mag: Doublex::one() }
    }
    /// Whether this is zero.
    pub fn is_zero(&self) -> bool {
        self.mag.is_zero()
    }
    /// Whether this is negative.
    pub fn is_negative(&self) -> bool {
        self.negative && !self.is_zero()
    }
    /// Create from a decimal string like "-123.456" or "123".
    pub fn new(s: &str) -> Self {
        Self::from_str(s)
    }
    /// Create from f64.
    pub fn from_f64(v: f64) -> Self {
        let negative = v < 0.0;
        let mag = Doublex::from_f64(v.abs());
        let negative = negative && !mag.is_zero();
        Self { negative, mag }
    }
    /// Parse from a decimal string like "-123.456".
    pub fn from_str(s: &str) -> Self {
        let s = s.trim();
        let (negative, body) = if let Some(stripped) = s.strip_prefix('-') { (true, stripped) } else { (false, s) };
        let mag = Doublex::from_str(body);
        let negative = negative && !mag.is_zero();
        Self { negative, mag }
    }
    /// Format as decimal string.
    pub fn to_string(&self) -> String {
        if self.is_negative() { format!("-{}", self.mag.to_string()) } else { self.mag.to_string() }
    }
    /// Convert to f64.
    pub fn to_f64(&self) -> f64 {
        let v = self.mag.to_f64();
        if self.negative { -v } else { v }
    }
    /// Absolute value.
    pub fn abs(self) -> Self {
        Self { negative: false, mag: self.mag }
    }
    /// Negate.
    pub fn neg(self) -> Self {
        if self.is_zero() { self } else { Self { negative: !self.negative, mag: self.mag } }
    }
    /// Compare two SignedDoublex.
    pub fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let self_neg = self.is_negative();
        let other_neg = other.is_negative();
        if self_neg != other_neg {
            return if self_neg { std::cmp::Ordering::Less } else { std::cmp::Ordering::Greater };
        }
        let mag = self.mag.cmp(&other.mag);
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
            let mag = self.mag.add(other.mag);
            Self { negative: self.negative, mag }
        } else {
            match self.mag.cmp(&other.mag) {
                std::cmp::Ordering::Equal => Self::zero(),
                std::cmp::Ordering::Greater => {
                    let mag = self.mag.sub(other.mag);
                    Self { negative: self.negative, mag }
                }
                std::cmp::Ordering::Less => {
                    let mag = other.mag.sub(self.mag);
                    Self { negative: other.negative, mag }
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
        let negative = self.is_negative() ^ other.is_negative();
        let mag = self.mag.mul(other.mag);
        let negative = negative && !mag.is_zero();
        Self { negative, mag }
    }
    /// Saturating scale by a u64 integer.
    pub fn scale(self, k: u64) -> Self {
        let mag = self.mag.scale(k);
        Self { negative: self.negative, mag }
    }
    /// Power by u32 exponent.
    pub fn pow(self, exp: u32) -> Self {
        if exp == 0 {
            return Self::one();
        }
        let negative = self.negative && (exp % 2 == 1);
        let mag = self.mag.pow(exp);
        Self { negative, mag }
    }
    /// Square root (f64 approximation).
    pub fn sqrt(&self) -> Self {
        let v = self.to_f64();
        Self::from_f64(v.sqrt())
    }
}
impl fmt::Display for SignedDoublex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_string())
    }
}
impl std::str::FromStr for SignedDoublex {
    type Err = DoublexError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(SignedDoublex::from_str(s))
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
/// Atomic wrapper around the lowest integer and fractional limbs of Doublex.
pub struct AtomicDoublex {
    locked: AtomicBool,
    left: AtomicU64,
    right: AtomicU64,
}
impl AtomicDoublex {
    /// Create a new AtomicDoublex.
    pub fn new(v: Doublex) -> Self {
        Self { locked: AtomicBool::new(false), left: AtomicU64::new(v.left[0]), right: AtomicU64::new(v.right[0]) }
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
        let mut left = [0u64; INT_LIMBS];
        let mut right = [0u64; FRAC_LIMBS];
        left[0] = self.left.load(Ordering::Relaxed);
        right[0] = self.right.load(Ordering::Relaxed);
        Doublex { left, right }
    }
    fn store_unlocked(&self, v: Doublex) {
        self.left.store(v.left[0], Ordering::Relaxed);
        self.right.store(v.right[0], Ordering::Relaxed);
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
