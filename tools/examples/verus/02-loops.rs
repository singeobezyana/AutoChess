//! 02 · 循环不变量：Verus 证明循环正确性的核心手段。
//!
//!   bin/verus --crate-type=lib tools/examples/verus/02-loops.rs
//!
//! `invariant` 是进入循环前成立、每轮结束后仍成立的性质；`decreases` 给出终止度量。
//! 没有 invariant，循环出口处的状态对验证器是不可知的。
use vstd::prelude::*;

verus! {

spec fn sum_to(n: nat) -> nat
    decreases n,
{
    if n == 0 {
        0
    } else {
        n + sum_to((n - 1) as nat)
    }
}

// 计数：最朴素的循环不变量。
fn count_up(n: u64) -> (r: u64)
    ensures r == n,
{
    let mut i: u64 = 0;
    while i < n
        invariant i <= n,
        decreases n - i,
    {
        i = i + 1;
    }
    i
}

// 累加：不变量必须把「已经累加了什么」写清楚，否则出口处无法推出 ensures。
fn sum_first(n: u64) -> (r: u64)
    requires n < 1000,
    ensures r == sum_to(n as nat),
{
    let mut i: u64 = 0;
    let mut s: u64 = 0;
    while i < n
        invariant
            i <= n,
            n < 1000,
            s == sum_to(i as nat),
            // 溢出证明：s 与 i 线性相关，所以 s <= i * 1000 是归纳不变的，
            // 又 i < 1000，于是 s 远小于 u64::MAX。
            s <= i * 1000,
        decreases n - i,
    {
        i += 1;
        s += i;
        // sum_to(i) 的定义需要展开一次，SMT 才会把 s 与新的 i 对上。
        assert(s == sum_to(i as nat)) by {
            reveal(sum_to);
        };
    }
    s
}

} // verus!

fn main() {
    assert_eq!(count_up(5), 5);
}
