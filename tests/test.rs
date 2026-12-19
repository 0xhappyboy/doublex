#[cfg(test)]
mod tests {
    use doublex::AtomicDoublex;
    use doublex::Doublex;
    use doublex::doublex;
    use std::sync::atomic::Ordering;
    #[test]
    fn test_doublex_basic_ops() {
        let a = doublex!(3.5);
        let b = doublex!(2.7);
        let sum = a.add(b);
        assert!((sum.to_f64() - 6.2).abs() < 1e-9);
        let diff = a.sub(b);
        assert!((diff.to_f64() - 0.8).abs() < 1e-9);
        let prod = a.mul(b);
        assert!((prod.to_f64() - 3.5 * 2.7).abs() < 1e-6);
    }
    #[test]
    fn test_doublex_precision() {
        let a = doublex!(0.1);
        let b = doublex!(0.2);
        let sum = a.add(b);
        assert!((sum.to_f64() - 0.3).abs() < 1e-9);
        let c = doublex!(1.0 / 3.0);
        let d = doublex!(2.0 / 3.0);
        let sum2 = c.add(d);
        assert!((sum2.to_f64() - 1.0).abs() < 1e-6);
    }
    #[test]
    fn test_doublex_comparison() {
        let a = doublex!(1.0);
        let b = doublex!(1.000000001);
        let c = doublex!(2.0);
        assert!(a.lt(&b));
        assert!(b.lt(&c));
        assert!(a.le(&a));
        assert!(c.gt(&b));
        assert!(b.ge(&a));
        assert_eq!(a.min(b), a);
        assert_eq!(a.max(b), b);
    }
    #[test]
    fn test_doublex_sqrt_pow() {
        let four = doublex!(4.0);
        let two = four.sqrt();
        assert!((two.to_f64() - 2.0).abs() < 1e-6);
        let three = doublex!(3.0);
        let nine = three.pow(2);
        assert_eq!(nine.to_f64(), 9.0);
        let two_x = doublex!(2.0);
        let eight = two_x.pow(3);
        assert_eq!(eight.to_f64(), 8.0);
    }
    #[test]
    fn test_doublex_edge_cases() {
        let zero = Doublex::zero();
        let one = Doublex::one();
        assert!(zero.is_zero());
        assert!(!one.is_zero());
        let a = doublex!(0.999999999);
        let b = doublex!(0.000000001);
        let sum = a.add(b);
        assert_eq!(sum.to_f64(), 1.0);
        let c = doublex!(1.0);
        let d = doublex!(0.000000001);
        let diff = c.sub(d);
        assert!((diff.to_f64() - 0.999999999).abs() < 1e-9);
    }
    #[test]
    fn test_atomic_doublex_load_store() {
        let a = AtomicDoublex::new(doublex!(1.5));
        assert_eq!(a.load(Ordering::SeqCst), doublex!(1.5));
        a.store(doublex!(2.25), Ordering::SeqCst);
        assert_eq!(a.load(Ordering::SeqCst), doublex!(2.25));
    }
    #[test]
    fn test_atomic_doublex_fetch_add() {
        let a = AtomicDoublex::new(doublex!(1.0));
        let prev = a.fetch_add(doublex!(0.5), Ordering::SeqCst);
        assert_eq!(prev, doublex!(1.0));
        assert_eq!(a.load(Ordering::SeqCst), doublex!(1.5));
    }
    #[test]
    fn test_atomic_doublex_concurrent_add() {
        use std::sync::Arc;
        use std::thread;
        let a = Arc::new(AtomicDoublex::new(Doublex::zero()));
        let mut handles = vec![];
        for _ in 0..8 {
            let a = Arc::clone(&a);
            handles.push(thread::spawn(move || {
                for _ in 0..1000 {
                    a.fetch_add(doublex!(1.0), Ordering::Relaxed);
                }
            }));
        }
        for h in handles {
            h.join().unwrap();
        }
        assert!((a.load(Ordering::SeqCst).to_f64() - 8000.0).abs() < 1e-6);
    }
    #[tokio::test(flavor = "multi_thread", worker_threads = 8)]
    async fn test_atomic_doublex_tokio_concurrent_add() {
        use std::sync::Arc;
        let a = Arc::new(AtomicDoublex::new(Doublex::zero()));
        let mut handles = vec![];
        for _ in 0..8 {
            let a = Arc::clone(&a);
            handles.push(tokio::spawn(async move {
                for _ in 0..1000 {
                    a.fetch_add(doublex!(1.0), Ordering::Relaxed);
                }
            }));
        }
        for h in handles {
            h.await.unwrap();
        }
        assert!((a.load(Ordering::SeqCst).to_f64() - 8000.0).abs() < 1e-6);
    }
    #[tokio::test(flavor = "multi_thread", worker_threads = 8)]
    async fn test_atomic_doublex_tokio_concurrent_mixed_ops() {
        use std::sync::Arc;
        let a = Arc::new(AtomicDoublex::new(doublex!(1000.0)));
        let mut handles = vec![];
        for i in 0..8 {
            let a = Arc::clone(&a);
            handles.push(tokio::spawn(async move {
                for _ in 0..500 {
                    if i % 2 == 0 {
                        a.fetch_add(doublex!(2.0), Ordering::Relaxed);
                    } else {
                        a.fetch_sub(doublex!(1.0), Ordering::Relaxed);
                    }
                }
            }));
        }
        for h in handles {
            h.await.unwrap();
        }
        // 4 threads * 500 * +2 = +4000, 4 threads * 500 * -1 = -2000
        assert!((a.load(Ordering::SeqCst).to_f64() - 3000.0).abs() < 1e-6);
    }
    #[tokio::test(flavor = "multi_thread", worker_threads = 8)]
    async fn test_atomic_doublex_tokio_concurrent_swap() {
        use std::sync::Arc;
        let a = Arc::new(AtomicDoublex::new(doublex!(0.0)));
        let mut handles = vec![];
        for i in 0..8 {
            let a = Arc::clone(&a);
            handles.push(tokio::spawn(async move {
                for _ in 0..1000 {
                    a.swap(doublex!(i as f64 + 1.0), Ordering::Relaxed);
                }
            }));
        }
        for h in handles {
            h.await.unwrap();
        }
        // Final value must be one of the swapped values, not a torn read.
        let final_val = a.load(Ordering::SeqCst);
        assert!(final_val.ge(&doublex!(1.0)) && final_val.le(&doublex!(8.0)));
    }
    // Astronomical / extreme scenarios (no assertions, results printed)
    #[test]
    fn test_doublex_astronomical_scale_chain() {
        // Build up a huge integer-part value by repeated multiplication.
        // 1.000000001^64 grows through the fractional carry path many times.
        let base = doublex!(1.000000001);
        let big = base.pow(64);
        println!("1.000000001^64 = left={} right={} f64={}", big.left, big.right, big.to_f64());
        // Large integer part via scale.
        let huge = Doublex { left: 9_000_000_000_000_000_000, right: 999_999_999 };
        let scaled = huge.scale(1_000_000_000);
        println!("huge.scale(1e9) = left={} right={}", scaled.left, scaled.right);
        // Multiply two near-max integer parts, check overflow behavior.
        let a = Doublex { left: 4_000_000_000_000_000_000, right: 123_456_789 };
        let b = Doublex { left: 3_000_000_000_000_000_000, right: 987_654_321 };
        let prod = a.mul(b);
        println!("astronomical mul = left={} right={}", prod.left, prod.right);
        // Deep power chain with fractional drift.
        let mut acc = doublex!(0.000000001);
        for i in 0..30 {
            acc = acc.mul(doublex!(1.000000001));
            if i % 10 == 0 {
                println!("drift step {} = left={} right={} f64={}", i, acc.left, acc.right, acc.to_f64());
            }
        }
        println!("final drift = left={} right={} f64={}", acc.left, acc.right, acc.to_f64());
    }
    #[test]
    fn test_doublex_astronomical_subtract_cancel() {
        // Construct two very close huge values and subtract: precision cancellation.
        let a = Doublex { left: 9_999_999_999_999_999_999, right: 999_999_999 };
        let b = Doublex { left: 9_999_999_999_999_999_998, right: 999_999_998 };
        let diff = a.sub(b);
        println!("cancellation diff = left={} right={} f64={}", diff.left, diff.right, diff.to_f64());
        // Subtract a tiny value from a huge value repeatedly.
        let mut v = Doublex { left: 1_000_000_000_000_000_000, right: 0 };
        let tiny = doublex!(0.000000001);
        for i in 0..20 {
            v = v.sub(tiny);
            if i % 5 == 0 {
                println!("huge-minus-tiny step {} = left={} right={}", i, v.left, v.right);
            }
        }
        println!("huge-minus-tiny final = left={} right={} f64={}", v.left, v.right, v.to_f64());
    }
    #[test]
    fn test_doublex_astronomical_sqrt_pow() {
        // sqrt of a huge value, then square it back.
        let huge = Doublex { left: 8_000_000_000_000_000_000, right: 0 };
        let root = huge.sqrt();
        println!("sqrt(huge) = left={} right={} f64={}", root.left, root.right, root.to_f64());
        let back = root.mul(root);
        println!("root^2 = left={} right={} f64={}", back.left, back.right, back.to_f64());
        // High exponent pow on a fraction.
        let frac = doublex!(0.999999999);
        let p = frac.pow(100);
        println!("0.999999999^100 = left={} right={} f64={}", p.left, p.right, p.to_f64());
        // pow on 1.000000001 with large exponent via repeated mul (pow itself loops).
        let base = doublex!(1.000000001);
        let p2 = base.pow(50);
        println!("1.000000001^50 = left={} right={} f64={}", p2.left, p2.right, p2.to_f64());
    }
    #[tokio::test(flavor = "multi_thread", worker_threads = 16)]
    async fn test_atomic_doublex_astronomical_concurrent_stress() {
        use std::sync::Arc;
        let a = Arc::new(AtomicDoublex::new(doublex!(0.0)));
        let mut handles = vec![];
        // 16 tasks, each doing 10_000 mixed operations on huge values.
        for i in 0..16 {
            let a = Arc::clone(&a);
            handles.push(tokio::spawn(async move {
                for j in 0..10_000 {
                    if (i + j) % 3 == 0 {
                        a.fetch_add(doublex!(0.000000001), Ordering::Relaxed);
                    } else if (i + j) % 3 == 1 {
                        a.fetch_sub(doublex!(0.000000001), Ordering::Relaxed);
                    } else {
                        a.fetch_mul(doublex!(1.000000001), Ordering::Relaxed);
                    }
                }
            }));
        }
        for h in handles {
            h.await.unwrap();
        }
        let final_val = a.load(Ordering::SeqCst);
        println!("astronomical concurrent stress final = left={} right={} f64={}", final_val.left, final_val.right, final_val.to_f64());
    }
    #[tokio::test(flavor = "multi_thread", worker_threads = 16)]
    async fn test_atomic_doublex_astronomical_concurrent_swap_stress() {
        use std::sync::Arc;
        let a = Arc::new(AtomicDoublex::new(Doublex { left: 0, right: 0 }));
        let mut handles = vec![];
        for i in 0..16 {
            let a = Arc::clone(&a);
            handles.push(tokio::spawn(async move {
                for j in 0..10_000 {
                    let v = Doublex { left: (i as u64) * 1_000_000_000_000 + j as u64, right: (j as u64) % 1_000_000_000 };
                    a.swap(v, Ordering::Relaxed);
                }
            }));
        }
        for h in handles {
            h.await.unwrap();
        }
        let final_val = a.load(Ordering::SeqCst);
        println!("astronomical concurrent swap stress final = left={} right={} f64={}", final_val.left, final_val.right, final_val.to_f64());
    }
    #[test]
    fn test_doublex_astronomical_mul_overflow_probe() {
        // Probe behavior near u64 boundary for left after multiplication.
        let a = Doublex { left: 184_467_440_737_095_516, right: 0 };
        let b = doublex!(100.0);
        let p = a.mul(b);
        println!("overflow probe mul = left={} right={}", p.left, p.right);
        // Scale near overflow.
        let s = a.scale(100);
        println!("overflow probe scale = left={} right={}", s.left, s.right);
        // Add carry across 1e9 boundary repeatedly.
        let mut v = Doublex { left: 0, right: 999_999_999 };
        for i in 0..5 {
            v = v.add(doublex!(0.000000001));
            println!("carry probe step {} = left={} right={}", i, v.left, v.right);
        }
    }
    #[test]
    fn test_doublex_carry_to_integer() {
        let a = doublex!(10.1);
        let b = doublex!(1.9);
        let sum = a.add(b);
        assert_eq!(sum.left, 12);
        assert_eq!(sum.right, 0);
        let c = doublex!(9.9);
        let d = doublex!(0.1);
        let sum2 = c.add(d);
        assert_eq!(sum2.left, 10);
        assert_eq!(sum2.right, 0);
        // right sum exactly equals SCALE
        let e = Doublex { left: 5, right: 500_000_000 };
        let f = Doublex { left: 5, right: 500_000_000 };
        let sum3 = e.add(f);
        assert_eq!(sum3.left, 11);
        assert_eq!(sum3.right, 0);
    }
}
