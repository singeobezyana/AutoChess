//! 03 · 带数据结构的后置条件：把「没找到」写成全称量词。
//!
//!   bin/verus --crate-type=lib tools/examples/verus/03-search.rs
//!
//! `v@` 是 Vec 的数学视图（Seq<u32>），验证时用它描述内容，运行时不产生开销。
use vstd::prelude::*;

verus! {

fn linear_search(v: &[u32], key: u32) -> (r: Option<usize>)
    ensures
        match r {
            // 找到了：下标合法，且那个位置确实是 key。
            Some(i) => i < v.len() && v@[i as int] == key,
            // 没找到：任意合法下标都不是 key。
            None => forall|j: int| 0 <= j < v@.len() ==> v@[j] != key,
        },
{
    let mut i: usize = 0;
    while i < v.len()
        invariant
            i <= v.len(),
            // 「已扫过的前缀里没有 key」——这条不变量直接支撑 None 分支的 ensures。
            forall|j: int| 0 <= j < i ==> v@[j] != key,
        decreases v.len() - i,
    {
        if v[i] == key {
            return Some(i);
        }
        i = i + 1;
    }
    None
}

} // verus!
