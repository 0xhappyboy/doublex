<h1 align="center">
    doublex
</h1>
<h4 align="center">
Fixed-point decimal library with 100-digit precision, based on pure integer limb arithmetic.
</h4>
<p align="center">
  <a href="https://github.com/0xhappyboy/doublex/LICENSE"><img src="https://img.shields.io/badge/Apache2.0-d1d1f6.svg?style=flat&labelColor=1C2C2E&color=BEC5C9&logo=googledocs&label=license&logoColor=BEC5C9" alt="License"></a>
</p>
<p align="center">
<a href="./README_zh-CN.md">简体中文</a> | <a href="./README.md">English</a>
</p>

## Types

| Type            | Description                             |
| --------------- | --------------------------------------- |
| `Doublex`       | Unsigned fixed-point, range [0, 10^100) |
| `SignedDoublex` | Signed version with sign flag           |
| `AtomicDoublex` | Thread-safe wrapper with spin-lock      |

## Usage

```rust
use doublex::{doublex, doublex_signed, Doublex, SignedDoublex};
// Create from string (full precision)
let a = Doublex::new("123.456");
let b = doublex!("0.000000001");
// Signed
let c = SignedDoublex::new("-999.999");
let d = doublex_signed!("-0.000000001");
// Basic arithmetic
let sum = a.add(b);
let diff = a.sub(b);
let prod = a.mul(b);
```

## Precision

- Integer part: 100 digits (10 limbs × 10 digits)
- Fractional part: 100 digits (10 limbs × 10 digits)
- All arithmetic is exact within this range; overflow saturates silently

## Performance

Limb-based arithmetic avoids floating-point unit bottlenecks. Typical operations run in tens of nanoseconds. See `test_chaos.rs` benchmarks.
