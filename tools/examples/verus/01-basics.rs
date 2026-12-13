//! 01 · Verus 的三层写法：spec（数学）/ exec（可执行）/ proof（证明）。
//!
//!   bin/verus --crate-type=lib tools/examples/verus/01-basics.rs
//!
//! 读法：`spec fn` 只出现在规范里，编译后消失；`fn` 是真正编译成机器码的代码，
//! `requires/ensures` 是它的契约；`proof fn` 只做推导，运行时不存在。
use vstd::prelude::*;

verus! {

spec fn max_spec(a: u32, b: u32) -> u32 {
    if a >= b { a } else { b }
}

// exec 层：实现必须满足 ensures。分支与规范同构，SMT 可直接证出。
fn max(a: u32, b: u32) -> (r: u32)
    ensures r == max_spec(a, b),
{
    if a >= b { a } else { b }
}

// proof 层：只讲数学性质，不产生代码。交换律对 SMT 是显然的。
proof fn max_commutes(a: u32, b: u32)
    ensures max_spec(a, b) == max_spec(b, a),
{
}

// 无溢出前提下的加法交换律：u32 加法在 requires 之外会溢出，所以显式限定范围。
fn add(a: u32, b: u32) -> (r: u32)
    requires a + b <= u32::MAX,
    ensures r == a + b,
{
    a + b
}

} // verus!

fn main() {
    // 验证过的函数也能正常当普通 Rust 代码运行。
    assert_eq!(max(3, 7), 7);
}
