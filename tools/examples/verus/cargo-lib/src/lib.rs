//! Verus + Cargo：验证与常规构建、测试共用同一套工程结构。
//!
//!   cargo verus verify      # 验证（bin/ 需在 PATH 上）
//!   cargo build             # 普通构建，ghost/proof 代码被擦除
//!   cargo test              # 验证过的函数照样能跑单测
//!
//! 约定：crate 内用 `verus! { ... }` 包裹，规范写在 `pub fn` 的 requires/ensures 上；
//! `vstd` 用与 Verus 发行版一致的精确版本（见 Cargo.toml）。
use vstd::prelude::*;

verus! {

// —— 1. 纯算术契约 —————————————————————————————————————————————
pub open spec fn clamp_spec(x: u32, lo: u32, hi: u32) -> u32 {
    if x < lo {
        lo
    } else if x > hi {
        hi
    } else {
        x
    }
}

pub fn clamp_u32(x: u32, lo: u32, hi: u32) -> (r: u32)
    requires lo <= hi,
    ensures
        lo <= r <= hi,
        r == x || r == lo || r == hi,
        x < lo ==> r == lo,
        x > hi ==> r == hi,
        r == clamp_spec(x, lo, hi),
{
    if x < lo {
        lo
    } else if x > hi {
        hi
    } else {
        x
    }
}

// 只在 proof 层出现的性质：clamp 是幂等的。
// 注意 spec 里不能调用 exec fn，所以共享的是 `clamp_spec` 这个 spec fn。
proof fn clamp_idempotent(x: u32, lo: u32, hi: u32)
    requires lo <= hi,
    ensures clamp_spec(clamp_spec(x, lo, hi), lo, hi) == clamp_spec(x, lo, hi),
{
}

// —— 2. 带循环不变量的 Vec 查询 ————————————————————————————————————
pub fn max_slice(v: &[u32]) -> (r: u32)
    requires v.len() > 0,
    ensures
        forall|i: int| 0 <= i < v@.len() ==> v@[i] <= r,
        exists|i: int| 0 <= i < v@.len() && v@[i] == r,
{
    let mut m: u32 = v[0];
    let mut i: usize = 1;
    while i < v.len()
        invariant
            1 <= i <= v.len(),
            // m 是所有已扫描元素的上界……
            forall|j: int| 0 <= j < i ==> v@[j] <= m,
            // ……并且确实取自某个已扫描元素。
            exists|j: int| 0 <= j < i && v@[j] == m,
        decreases v.len() - i,
    {
        if v[i] > m {
            m = v[i];
        }
        i += 1;
    }
    m
}

} // verus!

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_works() {
        assert_eq!(clamp_u32(5, 0, 10), 5);
        assert_eq!(clamp_u32(15, 0, 10), 10);
        assert_eq!(clamp_u32(0, 3, 10), 3);
    }

    #[test]
    fn clamp_is_stable() {
        // 验证过的性质在运行时也成立：再 clamp 一次结果不变。
        let once = clamp_u32(42, 0, 10);
        assert_eq!(clamp_u32(once, 0, 10), once);
    }

    #[test]
    fn max_slice_works() {
        assert_eq!(max_slice(&[3, 9, 2]), 9);
    }
}
