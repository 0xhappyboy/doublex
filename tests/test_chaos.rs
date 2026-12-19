#[cfg(test)]
mod tests {
    use doublex::{AtomicDoublex, Doublex, SignedDoublex};
    use doublex::{doublex, doublex_signed};
    use std::sync::Arc;
    use std::sync::atomic::Ordering;
    #[test]
    fn test_signed_basic_ops() {
        let a = doublex_signed!("-3.5");
        let b = doublex_signed!("2.7");
        let sum = a.add(b);
        let diff = a.sub(b);
        let prod = a.mul(b);
        println!("sum  = {} f64={}", sum, sum.to_f64());
        println!("diff = {} f64={}", diff, diff.to_f64());
        println!("prod = {} f64={} left={:?} right={:?} neg={}", prod, prod.to_f64(), prod.mag.left, prod.mag.right, prod.negative);
        assert!((sum.to_f64() - (-0.8)).abs() < 1e-9);
        assert!((diff.to_f64() - (-6.2)).abs() < 1e-9);
        assert!((prod.to_f64() - (-9.45)).abs() < 1e-6);
    }
    #[test]
    fn test_signed_cancellation() {
        let a = doublex_signed!("10.0");
        let b = doublex_signed!("-10.0");
        let sum = a.add(b);
        assert!(sum.is_zero());
        assert!(!sum.is_negative());
        assert_eq!(sum.to_f64(), 0.0);
        let c = doublex_signed!("-0.000000001");
        let d = doublex_signed!("0.000000001");
        assert!(c.add(d).is_zero());
    }
    #[test]
    fn test_signed_zero_sign() {
        let z = doublex_signed!("-0.0");
        assert!(z.is_zero());
        assert!(!z.is_negative());
        assert_eq!(z.to_f64(), 0.0);
    }
    #[test]
    fn test_signed_comparison() {
        let a = doublex_signed!("-2.0");
        let b = doublex_signed!("-1.0");
        let c = doublex_signed!("0.0");
        let d = doublex_signed!("1.0");
        assert!(a.lt(&b));
        assert!(b.lt(&c));
        assert!(c.lt(&d));
        assert!(d.gt(&a));
        assert_eq!(a.min(b.clone()), a);
        assert_eq!(a.max(b.clone()), b);
        assert_eq!(a.abs(), doublex_signed!("2.0"));
        assert_eq!(a.neg(), doublex_signed!("2.0"));
    }
    #[test]
    fn test_signed_pow_sign() {
        let a = doublex_signed!("-2.0");
        assert_eq!(a.pow(0), doublex_signed!("1.0"));
        assert_eq!(a.pow(1), doublex_signed!("-2.0"));
        assert_eq!(a.pow(2), doublex_signed!("4.0"));
        assert_eq!(a.pow(3), doublex_signed!("-8.0"));
    }
    #[test]
    fn test_signed_large_small_mix() {
        let huge = SignedDoublex::from_str("9000000000000000000");
        let tiny = SignedDoublex::from_str("-0.000000001");
        let sum = huge.add(tiny.clone());
        assert!(sum.lt(&huge), "huge + tiny must be less than huge");
        assert_eq!(sum.negative, false);
        assert_eq!(sum.to_string(), "8999999999999999999.999999999");
        let neg_huge = SignedDoublex::from_str("-9000000000000000000");
        let sum2 = neg_huge.add(tiny);
        assert!(sum2.lt(&neg_huge), "neg_huge + tiny must be less than neg_huge");
        assert_eq!(sum2.negative, true);
    }
    #[test]
    fn test_signed_chaos_sequential() {
        let mut acc = SignedDoublex::zero();
        let mut f_acc = 0.0f64;
        let values: [&str; 11] = ["-1234.567891234", "0.000000001", "-0.000000001", "9000000000.5", "-9000000000.5", "42.0", "-42.0", "0.999999999", "-0.999999999", "1.000000001", "-1.000000001"];
        for i in 0..1000 {
            let v: f64 = values[i % values.len()].parse().unwrap();
            let sv = doublex_signed!(values[i % values.len()]);
            acc = acc.add(sv);
            f_acc += v;
            if i % 100 == 0 {
                let diff = (acc.to_f64() - f_acc).abs();
                assert!(diff < 1e-4, "diverged at i={}: {} vs {}", i, acc.to_f64(), f_acc);
            }
        }
    }
    #[tokio::test(flavor = "multi_thread", worker_threads = 16)]
    async fn test_signed_chaos_concurrent() {
        let acc = Arc::new(tokio::sync::Mutex::new(SignedDoublex::zero()));
        let mut handles = vec![];
        let ops: [&str; 8] = ["0.000000001", "-0.000000001", "1.0", "-1.0", "1000.5", "-1000.5", "9000000000.0", "-9000000000.0"];
        for t in 0..16 {
            let acc = Arc::clone(&acc);
            handles.push(tokio::spawn(async move {
                for j in 0..2000 {
                    let sv = doublex_signed!(ops[(t + j) % ops.len()]);
                    let mut guard = acc.lock().await;
                    *guard = guard.add(sv);
                }
            }));
        }
        for h in handles {
            h.await.unwrap();
        }
        let final_val = acc.lock().await.clone();
        assert!(final_val.to_f64().is_finite());
        eprintln!("signed chaos concurrent final = {}", final_val.to_f64());
    }
    #[test]
    fn test_atomic_unsigned_chaos() {
        let a = AtomicDoublex::new(doublex!("0.0"));
        let ops: [&str; 6] = ["0.000000001", "1.0", "1000.0", "9000000000.0", "0.5", "0.999999999"];
        for i in 0..5000 {
            a.fetch_add(doublex!(ops[i % ops.len()]), Ordering::Relaxed);
        }
        let final_val = a.load(Ordering::SeqCst);
        assert!(final_val.to_f64().is_finite());
        eprintln!("atomic unsigned chaos final = {}", final_val.to_f64());
    }
    #[tokio::test(flavor = "multi_thread", worker_threads = 16)]
    async fn test_atomic_unsigned_chaos_concurrent() {
        let a = Arc::new(AtomicDoublex::new(doublex!("0.0")));
        let mut handles = vec![];
        for t in 0..16 {
            let a = Arc::clone(&a);
            handles.push(tokio::spawn(async move {
                for j in 0..5000 {
                    let v = match (t + j) % 4 {
                        0 => "0.000000001",
                        1 => "1.0",
                        2 => "1000.5",
                        _ => "9000000000.0",
                    };
                    a.fetch_add(doublex!(v), Ordering::Relaxed);
                }
            }));
        }
        for h in handles {
            h.await.unwrap();
        }
        let final_val = a.load(Ordering::SeqCst);
        assert!(final_val.to_f64().is_finite());
        eprintln!("atomic unsigned chaos concurrent final = {}", final_val.to_f64());
    }
    #[test]
    fn test_signed_unsigned_conversion_consistency() {
        let values: [&str; 5] = ["-123.456", "-0.000000001", "0.0", "0.000000001", "123.456"];
        for v in values {
            let u = doublex!(v.trim_start_matches('-'));
            let s = doublex_signed!(v);
            assert_eq!(u.to_string(), s.mag.to_string());
            assert_eq!(s.negative, v.starts_with('-'));
        }
    }
    #[test]
    fn test_signed_sub_underflow_to_negative() {
        let a = doublex_signed!("1.0");
        let b = doublex_signed!("2.0");
        let diff = a.sub(b);
        assert!(diff.is_negative());
        assert!((diff.to_f64() - (-1.0)).abs() < 1e-9);
    }
    #[test]
    fn test_signed_mul_sign_chaos() {
        let cases: [(&str, &str, f64); 6] = [("-2.0", "3.0", -6.0), ("-2.0", "-3.0", 6.0), ("2.0", "3.0", 6.0), ("2.0", "-3.0", -6.0), ("-0.5", "0.0", 0.0), ("-0.000000001", "0.000000001", -0.000000000000000001)];
        for (a, b, expected) in cases {
            let prod = doublex_signed!(a).mul(doublex_signed!(b));
            assert!((prod.to_f64() - expected).abs() < 1e-12, "{} * {} = {}", a, b, prod.to_f64());
        }
    }
    #[test]
    fn test_extreme_signed_bulk_mixed() {
        let start = std::time::Instant::now();
        let mut acc = SignedDoublex::zero();
        let ops: [&str; 12] = ["9000000000000000000.0", "-9000000000000000000.0", "0.000000001", "-0.000000001", "1234.567891234", "-1234.567891234", "0.999999999", "-0.999999999", "1.000000001", "-1.000000001", "42.0", "-42.0"];
        for i in 0..2_000_000 {
            acc = acc.add(doublex_signed!(ops[i % ops.len()]));
        }
        let elapsed = start.elapsed();
        eprintln!("extreme signed bulk mixed: 2_000_000 ops in {:?} ({:.2} ns/op), final = {}", elapsed, elapsed.as_nanos() as f64 / 2_000_000.0, acc.to_f64());
    }
    #[test]
    fn test_extreme_signed_saturating_chain() {
        let start = std::time::Instant::now();
        let mut acc = doublex_signed!("1.0");
        let factor = doublex_signed!("1.000000001");
        for _ in 0..500_000 {
            acc = acc.mul(factor.clone());
        }
        let elapsed = start.elapsed();
        eprintln!("extreme signed mul chain: 500_000 ops in {:?} ({:.2} ns/op), final = {} left={:?} right={:?}", elapsed, elapsed.as_nanos() as f64 / 500_000.0, acc.to_f64(), acc.mag.left, acc.mag.right);
    }
    #[test]
    fn test_extreme_unsigned_saturating_chain() {
        let start = std::time::Instant::now();
        let mut acc = doublex!("1.0");
        let factor = doublex!("1.000000001");
        for _ in 0..500_000 {
            acc = acc.mul(factor.clone());
        }
        let elapsed = start.elapsed();
        eprintln!("extreme unsigned mul chain: 500_000 ops in {:?} ({:.2} ns/op), final = {} left={:?} right={:?}", elapsed, elapsed.as_nanos() as f64 / 500_000.0, acc.to_f64(), acc.left, acc.right);
    }
    #[test]
    fn test_extreme_signed_pow_chain() {
        let start = std::time::Instant::now();
        let base = doublex_signed!("1.000000001");
        let mut acc = SignedDoublex::one();
        for _ in 0..100 {
            acc = acc.mul(base.pow(1000).clone());
        }
        let elapsed = start.elapsed();
        eprintln!("extreme signed pow chain: 100 * pow(1000) in {:?}, final = {} left={:?} right={:?}", elapsed, acc.to_f64(), acc.mag.left, acc.mag.right);
    }
    #[test]
    fn test_extreme_signed_scale_chain() {
        let start = std::time::Instant::now();
        let mut acc = doublex_signed!("1.0");
        for k in 0..200_000u64 {
            acc = acc.scale((k % 1000) + 1);
        }
        let elapsed = start.elapsed();
        eprintln!("extreme signed scale chain: 200_000 ops in {:?} ({:.2} ns/op), final = {} left={:?} right={:?}", elapsed, elapsed.as_nanos() as f64 / 200_000.0, acc.to_f64(), acc.mag.left, acc.mag.right);
    }
    #[tokio::test(flavor = "multi_thread", worker_threads = 32)]
    async fn test_extreme_atomic_unsigned_32threads() {
        let a = Arc::new(AtomicDoublex::new(doublex!("0.0")));
        let start = std::time::Instant::now();
        let mut handles = vec![];
        for t in 0..32 {
            let a = Arc::clone(&a);
            handles.push(tokio::spawn(async move {
                for j in 0..20_000 {
                    let v = match (t + j) % 5 {
                        0 => "0.000000001",
                        1 => "1.0",
                        2 => "1000.5",
                        3 => "9000000000.0",
                        _ => "0.999999999",
                    };
                    a.fetch_add(doublex!(v), Ordering::Relaxed);
                }
            }));
        }
        for h in handles {
            h.await.unwrap();
        }
        let elapsed = start.elapsed();
        let final_val = a.load(Ordering::SeqCst);
        eprintln!("extreme atomic 32 threads x 20_000 = 640_000 ops in {:?} ({:.2} ns/op), final = {}", elapsed, elapsed.as_nanos() as f64 / 640_000.0, final_val.to_f64());
    }
    #[tokio::test(flavor = "multi_thread", worker_threads = 32)]
    async fn test_extreme_signed_concurrent_32threads() {
        let acc = Arc::new(tokio::sync::Mutex::new(SignedDoublex::zero()));
        let start = std::time::Instant::now();
        let mut handles = vec![];
        let ops: [&str; 10] = ["9000000000000000000.0", "-9000000000000000000.0", "0.000000001", "-0.000000001", "1234.567891234", "-1234.567891234", "0.999999999", "-0.999999999", "1.000000001", "-1.000000001"];
        for t in 0..32 {
            let acc = Arc::clone(&acc);
            handles.push(tokio::spawn(async move {
                for j in 0..10_000 {
                    let sv = doublex_signed!(ops[(t + j) % ops.len()]);
                    let mut guard = acc.lock().await;
                    *guard = guard.add(sv);
                }
            }));
        }
        for h in handles {
            h.await.unwrap();
        }
        let elapsed = start.elapsed();
        let final_val = acc.lock().await.clone();
        eprintln!("extreme signed concurrent 32 threads x 10_000 = 320_000 ops in {:?} ({:.2} ns/op), final = {}", elapsed, elapsed.as_nanos() as f64 / 320_000.0, final_val.to_f64());
    }
    #[tokio::test(flavor = "multi_thread", worker_threads = 32)]
    async fn test_extreme_atomic_swap_32threads() {
        let a = Arc::new(AtomicDoublex::new(Doublex::zero()));
        let start = std::time::Instant::now();
        let mut handles = vec![];
        for t in 0..32 {
            let a = Arc::clone(&a);
            handles.push(tokio::spawn(async move {
                for j in 0..20_000 {
                    let mut left = [0u64; doublex::INT_LIMBS];
                    let mut right = [0u64; doublex::FRAC_LIMBS];
                    left[0] = (t as u64) * 1_000_000_000_000 + j as u64;
                    right[0] = (j as u64) % 1_000_000_000;
                    let v = Doublex { left, right };
                    a.swap(v, Ordering::Relaxed);
                }
            }));
        }
        for h in handles {
            h.await.unwrap();
        }
        let elapsed = start.elapsed();
        let final_val = a.load(Ordering::SeqCst);
        eprintln!("extreme atomic swap 32 threads x 20_000 = 640_000 ops in {:?} ({:.2} ns/op), final left={:?} right={:?}", elapsed, elapsed.as_nanos() as f64 / 640_000.0, final_val.left, final_val.right);
    }
    #[test]
    fn test_extreme_signed_boundary_oscillation() {
        let start = std::time::Instant::now();
        let max_mag = doublex_signed!("9000000000000000000.0");
        let mut acc = SignedDoublex::zero();
        for i in 0..1_000_000 {
            if i % 2 == 0 {
                acc = acc.add(max_mag.clone());
            } else {
                acc = acc.sub(max_mag.clone());
            }
        }
        let elapsed = start.elapsed();
        eprintln!("extreme signed boundary oscillation: 1_000_000 ops in {:?} ({:.2} ns/op), final = {} left={:?} right={:?} negative={}", elapsed, elapsed.as_nanos() as f64 / 1_000_000.0, acc.to_f64(), acc.mag.left, acc.mag.right, acc.negative);
    }
}
