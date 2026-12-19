#[cfg(test)]
mod tests {
    use doublex::{Doublex, FRAC_DIGITS, LIMB_BASE, SignedDoublex};
    use doublex::{doublex, doublex_signed};
    #[test]
    fn test_scale100_constants() {
        eprintln!("FRAC_DIGITS = {}", FRAC_DIGITS);
        eprintln!("LIMB_BASE = {}", LIMB_BASE);
        eprintln!("INT_LIMBS = {}", doublex::INT_LIMBS);
        eprintln!("FRAC_LIMBS = {}", doublex::FRAC_LIMBS);
    }
    #[test]
    fn test_scale100_new_precision() {
        let a = doublex!("0.1234567890123456789");
        eprintln!("a: {} f64={}", a.to_string(), a.to_f64());
        let b = doublex!("0.0000000000000000001");
        eprintln!("b: {} f64={}", b.to_string(), b.to_f64());
        let c = doublex!("0.9999999999999999999");
        eprintln!("c: {} f64={}", c.to_string(), c.to_f64());
    }
    #[test]
    fn test_scale100_add_carry_at_scale() {
        let a = Doublex::from_str("0.5");
        let b = Doublex::from_str("0.5");
        let sum = a.add(b);
        eprintln!("carry at scale: {}", sum.to_string());
        let c = Doublex::from_str("0.49999999999999999999");
        let d = Doublex::from_str("0.49999999999999999999");
        let sum2 = c.add(d);
        eprintln!("below scale: {}", sum2.to_string());
    }
    #[test]
    fn test_scale100_sub_borrow_at_scale() {
        let a = Doublex::from_str("1");
        let b = Doublex::from_str("0.0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000001");
        let diff = a.sub(b);
        eprintln!("borrow at scale: {}", diff.to_string());
    }
    #[test]
    fn test_scale100_smallest_fraction() {
        let tiny = Doublex::from_str("0.0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000001");
        let sum = tiny.add(tiny.clone());
        eprintln!("tiny add: {}", sum.to_string());
        let diff = tiny.sub(tiny.clone());
        eprintln!("tiny sub: {} is_zero={}", diff.to_string(), diff.is_zero());
    }
    #[test]
    fn test_scale100_large_integer_part() {
        let huge = Doublex::from_str("9999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999");
        let sum = huge.add(doublex!("1.0"));
        eprintln!("huge add: {}", sum.to_string());
    }
    #[test]
    fn test_scale100_signed_large_mix() {
        let huge = SignedDoublex::from_str("9999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999");
        let tiny = SignedDoublex::from_str("-0.0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000001");
        let sum = huge.add(tiny);
        eprintln!("signed large mix: {}", sum.to_string());
    }
    #[test]
    fn test_scale100_left_and_right_100_digits() {
        let int100 = "1234567890123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890";
        let frac100 = "9876543210987654321098765432109876543210987654321098765432109876543210987654321098765432109876543210";
        let s = format!("{}.{}", int100, frac100);
        let a = Doublex::from_str(&s);
        eprintln!("left100/right100 parse:");
        eprintln!("  int limbs = {:?}", a.left);
        eprintln!("  frac limbs = {:?}", a.right);
        eprintln!("  to_string = {}", a.to_string());
        let b = Doublex::from_str(&s);
        let sum = a.clone().add(b.clone());
        eprintln!("left100/right100 + itself:");
        eprintln!("  to_string = {}", sum.to_string());
        let diff = sum.sub(a.clone());
        eprintln!("left100/right100 roundtrip = {}", diff.to_string());
        let signed = SignedDoublex::from_str(&format!("-{}", s));
        eprintln!("signed left100/right100 = {}", signed.to_string());
        let neg = signed.neg();
        eprintln!("negated = {}", neg.to_string());
        let abs = neg.abs();
        eprintln!("abs = {}", abs.to_string());
    }
    #[test]
    fn test_scale100_left100_mul_left100() {
        let int100 = "1234567890123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890";
        let frac100 = "9876543210987654321098765432109876543210987654321098765432109876543210987654321098765432109876543210";
        let a = Doublex::from_str(&format!("{}.{}", int100, frac100));
        let prod = a.mul(a.clone());
        eprintln!("left100/right100 * itself:");
        eprintln!("  int limbs = {:?}", prod.left);
        eprintln!("  frac limbs = {:?}", prod.right);
        eprintln!("  to_string = {}", prod.to_string());
    }
    #[test]
    fn test_scale100_left100_scale() {
        let int100 = "1234567890123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890";
        let frac100 = "9876543210987654321098765432109876543210987654321098765432109876543210987654321098765432109876543210";
        let a = Doublex::from_str(&format!("{}.{}", int100, frac100));
        let scaled = a.scale(1_000_000_000);
        eprintln!("left100/right100 scale 1e9:");
        eprintln!("  int limbs = {:?}", scaled.left);
        eprintln!("  frac limbs = {:?}", scaled.right);
        eprintln!("  to_string = {}", scaled.to_string());
    }
    #[test]
    fn test_scale100_pow() {
        let base = Doublex::from_str("1.0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000001");
        let p = base.pow(10);
        eprintln!("(1 + 1e-100)^10 = {}", p.to_string());
    }
    #[test]
    fn test_scale100_sqrt_large() {
        let huge = Doublex::from_str("9999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999");
        let root = huge.sqrt();
        eprintln!("sqrt large = {}", root.to_string());
    }
    #[test]
    fn test_scale100_fraction_roundtrip() {
        let values: [&str; 6] = ["0.1", "0.2", "0.3", "0.3333333333333333", "0.6666666666666666", "0.9999999999999999999"];
        for v in values {
            let d = Doublex::new(v);
            let back = d.to_f64();
            let orig: f64 = v.parse().unwrap();
            eprintln!("roundtrip v={} -> {} -> back={} diff={}", v, d.to_string(), back, (back - orig).abs());
        }
    }
    #[test]
    fn test_scale100_chaos_bulk() {
        let mut acc = Doublex::zero();
        let values: [&str; 8] = ["0.0000000000000000001", "0.0000000000000000002", "1.0", "9000000000000000000.0", "0.5", "0.25", "0.125", "0.0625"];
        let start = std::time::Instant::now();
        for i in 0..1_000_000 {
            acc = acc.add(Doublex::new(values[i % values.len()]));
        }
        let elapsed = start.elapsed();
        eprintln!("scale100 bulk chaos: 1_000_000 ops in {:?} ({:.2} ns/op) final = {} f64={}", elapsed, elapsed.as_nanos() as f64 / 1_000_000.0, acc.to_string(), acc.to_f64());
    }
    #[test]
    fn test_scale100_boundary_oscillation() {
        let max_mag = Doublex::from_str("9999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999.9999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999");
        let mut acc = Doublex::zero();
        let start = std::time::Instant::now();
        for i in 0..1_000 {
            if i % 2 == 0 {
                acc = acc.add(max_mag.clone());
            } else {
                acc = acc.sub(max_mag.clone());
            }
        }
        let elapsed = start.elapsed();
        eprintln!("scale100 boundary oscillation: 1_000 ops in {:?} ({:.2} ns/op) is_zero={} final={}", elapsed, elapsed.as_nanos() as f64 / 1_000.0, acc.is_zero(), acc.to_string());
    }
}
