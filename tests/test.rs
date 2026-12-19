#[cfg(test)]
mod tests {
    use doublex::{AtomicDoublex, Doublex, doublex};
    use std::sync::atomic::Ordering;
    fn from_parts(left: u64, right: u64) -> Doublex {
        let mut l = [0u64; doublex::INT_LIMBS];
        let mut r = [0u64; doublex::FRAC_LIMBS];
        l[0] = left;
        r[0] = right;
        Doublex { left: l, right: r }
    }
    #[test]
    fn test_doublex_basic_ops() {
        let a = doublex!("3.5");
        let b = doublex!("2.7");
        let sum = a.add(b);
        assert!((sum.to_f64() - 6.2).abs() < 1e-9);
        let diff = a.sub(b);
        assert!((diff.to_f64() - 0.8).abs() < 1e-9);
        let prod = a.mul(b);
        assert!((prod.to_f64() - 3.5 * 2.7).abs() < 1e-6);
    }
    #[test]
    fn test_doublex_precision() {
        let a = doublex!("0.1");
        let b = doublex!("0.2");
        let sum = a.add(b);
        assert!((sum.to_f64() - 0.3).abs() < 1e-9);
        let c = doublex!("0.3333333333333333");
        let d = doublex!("0.6666666666666666");
        let sum2 = c.add(d);
        assert!((sum2.to_f64() - 1.0).abs() < 1e-6);
    }
    #[test]
    fn test_doublex_comparison() {
        let a = doublex!("1.0");
        let b = doublex!("1.000000001");
        let c = doublex!("2.0");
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
        let four = doublex!("4.0");
        let two = four.sqrt();
        assert!((two.to_f64() - 2.0).abs() < 1e-6);
        let three = doublex!("3.0");
        let nine = three.pow(2);
        assert_eq!(nine.to_f64(), 9.0);
        let two_x = doublex!("2.0");
        let eight = two_x.pow(3);
        assert_eq!(eight.to_f64(), 8.0);
    }
    #[test]
    fn test_doublex_edge_cases() {
        let zero = Doublex::zero();
        let one = Doublex::one();
        assert!(zero.is_zero());
        assert!(!one.is_zero());
        let a = doublex!("0.999999999");
        let b = doublex!("0.000000001");
        let sum = a.add(b);
        assert_eq!(sum.to_f64(), 1.0);
        let c = doublex!("1.0");
        let d = doublex!("0.000000001");
        let diff = c.sub(d);
        assert!((diff.to_f64() - 0.999999999).abs() < 1e-9);
    }
    #[test]
    fn test_atomic_doublex_load_store() {
        let a = AtomicDoublex::new(doublex!("1.5"));
        assert_eq!(a.load(Ordering::SeqCst), doublex!("1.5"));
        a.store(doublex!("2.25"), Ordering::SeqCst);
        assert_eq!(a.load(Ordering::SeqCst), doublex!("2.25"));
    }
    #[test]
    fn test_atomic_doublex_fetch_add() {
        let a = AtomicDoublex::new(doublex!("1.0"));
        let prev = a.fetch_add(doublex!("0.5"), Ordering::SeqCst);
        assert_eq!(prev, doublex!("1.0"));
        assert_eq!(a.load(Ordering::SeqCst), doublex!("1.5"));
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
                    a.fetch_add(doublex!("1.0"), Ordering::Relaxed);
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
                    a.fetch_add(doublex!("1.0"), Ordering::Relaxed);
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
        let a = Arc::new(AtomicDoublex::new(doublex!("1000.0")));
        let mut handles = vec![];
        for i in 0..8 {
            let a = Arc::clone(&a);
            handles.push(tokio::spawn(async move {
                for _ in 0..500 {
                    if i % 2 == 0 {
                        a.fetch_add(doublex!("2.0"), Ordering::Relaxed);
                    } else {
                        a.fetch_sub(doublex!("1.0"), Ordering::Relaxed);
                    }
                }
            }));
        }
        for h in handles {
            h.await.unwrap();
        }
        assert!((a.load(Ordering::SeqCst).to_f64() - 3000.0).abs() < 1e-6);
    }
    #[tokio::test(flavor = "multi_thread", worker_threads = 8)]
    async fn test_atomic_doublex_tokio_concurrent_swap() {
        use std::sync::Arc;
        let a = Arc::new(AtomicDoublex::new(doublex!("0.0")));
        let mut handles = vec![];
        for i in 0..8 {
            let a = Arc::clone(&a);
            handles.push(tokio::spawn(async move {
                for _ in 0..1000 {
                    a.swap(doublex!(&(i as f64 + 1.0).to_string()), Ordering::Relaxed);
                }
            }));
        }
        for h in handles {
            h.await.unwrap();
        }
        let final_val = a.load(Ordering::SeqCst);
        assert!(final_val.ge(&doublex!("1.0")) && final_val.le(&doublex!("8.0")));
    }
    #[test]
    fn test_doublex_astronomical_scale_chain() {
        let base = doublex!("1.000000001");
        let big = base.pow(64);
        println!("1.000000001^64 = left={:?} right={:?} f64={}", big.left, big.right, big.to_f64());
        let huge = Doublex::from_str("9000000000000000000.999999999");
        let scaled = huge.scale(1_000_000_000);
        println!("huge.scale(1e9) = {}", scaled.to_string());
        let a = Doublex::from_str("4000000000000000000.123456789");
        let b = Doublex::from_str("3000000000000000000.987654321");
        let prod = a.mul(b);
        println!("astronomical mul = {}", prod.to_string());
        let mut acc = doublex!("0.000000001");
        for i in 0..30 {
            acc = acc.mul(doublex!("1.000000001"));
            if i % 10 == 0 {
                println!("drift step {} = left={:?} right={:?} f64={}", i, acc.left, acc.right, acc.to_f64());
            }
        }
        println!("final drift = left={:?} right={:?} f64={}", acc.left, acc.right, acc.to_f64());
    }
    #[test]
    fn test_doublex_astronomical_subtract_cancel() {
        let a = Doublex::from_str("9999999999999999999.999999999");
        let b = Doublex::from_str("9999999999999999998.999999998");
        let diff = a.sub(b);
        println!("cancellation diff = {}", diff.to_string());
        let mut v = Doublex::from_str("1000000000000000000");
        let tiny = doublex!("0.000000001");
        for i in 0..20 {
            v = v.sub(tiny.clone());
            if i % 5 == 0 {
                println!("huge-minus-tiny step {} = {}", i, v.to_string());
            }
        }
        println!("huge-minus-tiny final = {} f64={}", v.to_string(), v.to_f64());
    }
    #[test]
    fn test_doublex_astronomical_sqrt_pow() {
        let huge = Doublex::from_str("8000000000000000000");
        let root = huge.sqrt();
        println!("sqrt(huge) = {} f64={}", root.to_string(), root.to_f64());
        let back = root.mul(root);
        println!("root^2 = {} f64={}", back.to_string(), back.to_f64());
        let frac = doublex!("0.999999999");
        let p = frac.pow(100);
        println!("0.999999999^100 = {} f64={}", p.to_string(), p.to_f64());
        let base = doublex!("1.000000001");
        let p2 = base.pow(50);
        println!("1.000000001^50 = {} f64={}", p2.to_string(), p2.to_f64());
    }
    #[tokio::test(flavor = "multi_thread", worker_threads = 16)]
    async fn test_atomic_doublex_astronomical_concurrent_stress() {
        use std::sync::Arc;
        let a = Arc::new(AtomicDoublex::new(doublex!("0.0")));
        let mut handles = vec![];
        for i in 0..16 {
            let a = Arc::clone(&a);
            handles.push(tokio::spawn(async move {
                for j in 0..10_000 {
                    if (i + j) % 3 == 0 {
                        a.fetch_add(doublex!("0.000000001"), Ordering::Relaxed);
                    } else if (i + j) % 3 == 1 {
                        a.fetch_sub(doublex!("0.000000001"), Ordering::Relaxed);
                    } else {
                        a.fetch_mul(doublex!("1.000000001"), Ordering::Relaxed);
                    }
                }
            }));
        }
        for h in handles {
            h.await.unwrap();
        }
        let final_val = a.load(Ordering::SeqCst);
        println!("astronomical concurrent stress final = left={:?} right={:?} f64={}", final_val.left, final_val.right, final_val.to_f64());
    }
    #[tokio::test(flavor = "multi_thread", worker_threads = 16)]
    async fn test_atomic_doublex_astronomical_concurrent_swap_stress() {
        use std::sync::Arc;
        let a = Arc::new(AtomicDoublex::new(from_parts(0, 0)));
        let mut handles = vec![];
        for i in 0..16 {
            let a = Arc::clone(&a);
            handles.push(tokio::spawn(async move {
                for j in 0..10_000 {
                    let v = from_parts((i as u64) * 1_000_000_000_000 + j as u64, (j as u64) % 1_000_000_000);
                    a.swap(v, Ordering::Relaxed);
                }
            }));
        }
        for h in handles {
            h.await.unwrap();
        }
        let final_val = a.load(Ordering::SeqCst);
        println!("astronomical concurrent swap stress final = left={:?} right={:?} f64={}", final_val.left, final_val.right, final_val.to_f64());
    }
    #[test]
    fn test_doublex_astronomical_mul_overflow_probe() {
        let a = Doublex::from_str("184467440737095516");
        let b = doublex!("100.0");
        let p = a.mul(b);
        println!("overflow probe mul = {}", p.to_string());
        let s = a.scale(100);
        println!("overflow probe scale = {}", s.to_string());
        let mut v = from_parts(0, 999_999_999);
        for i in 0..5 {
            v = v.add(doublex!("0.000000001"));
            println!("carry probe step {} = left={:?} right={:?}", i, v.left, v.right);
        }
    }
    #[test]
    fn test_doublex_carry_to_integer() {
        let a = Doublex::from_str("10.1");
        let b = Doublex::from_str("1.9");
        let sum = a.add(b);
        assert_eq!(sum.to_string(), "12");
        let c = Doublex::from_str("9.9");
        let d = Doublex::from_str("0.1");
        let sum2 = c.add(d);
        assert_eq!(sum2.to_string(), "10");
        let e = Doublex::from_str("5.5");
        let f = Doublex::from_str("5.5");
        let sum3 = e.add(f);
        assert_eq!(sum3.to_string(), "11");
    }
}
