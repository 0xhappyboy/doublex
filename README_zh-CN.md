<h1 align="center">
    doublex
</h1>
<h4 align="center">
基于纯整数运算的定点小数库,提供100位十进制精度,解决浮点数精度漂移问题.
</h4>
<p align="center">
  <a href="https://github.com/0xhappyboy/doublex/LICENSE"><img src="https://img.shields.io/badge/Apache2.0-d1d1f6.svg?style=flat&labelColor=1C2C2E&color=BEC5C9&logo=googledocs&label=license&logoColor=BEC5C9" alt="License"></a>
</p>
<p align="center">
<a href="./README_zh-CN.md">简体中文</a> | <a href="./README.md">English</a>
</p>

## 类型

| 类型            | 说明                           |
| --------------- | ------------------------------ |
| `Doublex`       | 无符号定点数，范围 [0, 10^100) |
| `SignedDoublex` | 带符号版本，通过符号位实现     |
| `AtomicDoublex` | 基于自旋锁的线程安全封装       |

## 使用

```rust
use doublex::{doublex, doublex_signed, Doublex, SignedDoublex};
// 字符串创建（完整精度）
let a = Doublex::new("123.456");
let b = doublex!("0.000000001");
// 带符号
let c = SignedDoublex::new("-999.999");
let d = doublex_signed!("-0.000000001");
// 基础运算
let sum = a.add(b);
let diff = a.sub(b);
let prod = a.mul(b);
```

## 精度

- 整数部分：100 位（10 limb × 10 位）
- 小数部分：100 位（10 limb × 10 位）
- 范围内运算完全精确；溢出时静默饱和
