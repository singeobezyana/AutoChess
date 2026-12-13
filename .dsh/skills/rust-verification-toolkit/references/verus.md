# Verus

Rust 语法 + Z3 的静态验证器。`requires/ensures` 是契约，`verus!` 之外是普通 Rust。
官方指南：https://verus-lang.github.io/verus/guide/overview.html

## 安装原理（macOS / Linux 通用）

Verus 发行包自带 `rust_verify`（编译器前端）、`z3`、`vstd` 预编译库，但**不含 rustc**：
它要求机器上存在 `version.json` 里记录的**精确** rustup toolchain 名，例如
`1.100.1-aarch64-apple-darwin`。名字对不上就报：

```
verus: required rust toolchain 1.100.1-aarch64-apple-darwin not found
```

两个常见错误做法：

- 用 `rustup toolchain link <名字> $(rustc --print sysroot)`：能跑，但 `stable` 一升级
  链接内容就变，版本校验会突然失败。
- 直接用系统 `stable`：版本号必须一字不差，`1.100.1` 和 `1.100.2` 都不行。

正确做法就是装那个被 pin 的 toolchain（`scripts/install-verus.sh` 会自动做）：

```bash
rustup toolchain install 1.100.1-aarch64-apple-darwin --profile minimal
```

发行包目录：`verus`（CLI）、`rust_verify`（真正的前端）、`z3`、`libvstd.rlib`、
`libverus_builtin*.{rlib,dylib}`、`cargo-verus`、`version.json`。

## 两种工作模式

### A. 单文件（学习、试验、脚本化检查）

```bash
bin/verus --crate-type=lib examples/verus/01-basics.rs
# → verification results:: 3 verified, 0 errors
```

`--crate-type=lib` 必需：不给 `main` 时 rustc 按 bin crate 处理，会报
`` `main` function not found in crate ``。

### B. Cargo 工程（真项目用这个）

```bash
export PATH="$PWD/bin:$PATH"      # 让 cargo 找到 cargo-verus
cargo verus new --lib my-crate
cd my-crate && cargo verus verify
cargo build     # ghost/proof 代码被擦除，得到普通 Rust 产物
cargo test      # 验证过的函数照样能单测
```

`Cargo.toml` 两个关键点：

```toml
[dependencies]
vstd = "=0.0.0-2026-12-06-0432"   # 必须与发行版日期一致，否则类型不匹配

[package.metadata.verus]
verify = true
```

`vstd` 版本号就是发行版日期（`0.2026.12.06.d8ac11a` → `0.0.0-2026-12-06-0432`）。
升级 Verus 后这个依赖要手动跟着改，报错通常长这样：
`failed to select a version for the requirement vstd = ...`。

## 常用 flag

| flag | 用途 |
|---|---|
| `--crate-type=lib` | 无 `main` 的单文件验证 |
| `--verify-module <M>` / `--verify-only-module <M>` | 只验证某个模块（含/不含子模块），大项目提效 |
| `--verify-function <F>` | 只验证匹配的函数（支持 `*foo*`） |
| `--verify-root` | 只验证根模块 |
| `--time` / `--time-expanded` | 打印每函数/SMT 查询耗时，找慢点 |
| `--rlimit <FLOAT>` | 放宽单条 SMT 查询的资源上限（默认 100）；证明差一口气时用 |
| `--num-threads <N>` | 并行验证线程数 |
| `--smt-option <K=V>` | 直接透传 Z3 参数 |
| `--compile` | 不只验证，还产出可执行文件 |
| `--output-json` | 机器可读的验证结果 |
| `--export` / `--import` | 库 crate 的验证元数据导出/导入，避免重复验证依赖 |

## 报错 → 修法

| 报错 | 原因 | 修法 |
|---|---|---|
| `main function not found in crate` | 缺 `--crate-type=lib` | 加这个 flag |
| `cannot call function X with mode exec` | 在 spec 里调了 `exec fn` | 抽一个 `spec fn`，或给函数标 `#[verifier::spec]` |
| `possible arithmetic underflow/overflow` | 没证明不会溢出 | 加 `requires` 上界，或加归纳不变量（见下） |
| `postcondition not satisfied` | 循环缺 invariant / 需要展开定义 | 补 `invariant`；补 `assert(...) by { reveal(f); }` |
| `precondition not satisfied` | 调用处缺前提 | 在调用点 `assert(...)` 或把它加进外层 invariant |
| `assertion failed` | SMT 推不出这一小步 | `assert(...) by { reveal(f); }`；拆成更小的 lemma |
| `required rust toolchain ... not found` | pin 的 toolchain 没装 | `rustup toolchain install <version.json 里的名字>` |
| `could not find vstd`（cargo 模式） | 依赖版本对不上 | 对齐 `vstd = "=0.0.0-YYYY-MM-DD-HHMM"` |
| `in ensures clause of public function, cannot refer to private function` | `pub fn` 的 ensures 引用了私有 `spec fn` | 把 `spec fn` 改成 `pub` |
| `non-private spec function must be marked open or closed` | Verus 要求显式声明规范体是否公开 | 写 `pub open spec fn`（或 `pub closed`） |
| `if` and `else` have incompatible types: expected u32, found int | spec 里的整数字面量默认 `int` | 两边都加 `as int`，或改用 `x as int + 1` 这类显式写法 |

## 证明技巧（按使用频率排序）

1. **循环不变量要写到"能推出 ensures"的程度**，不是写到"看起来成立"。判断标准：
   把循环当成任意多次迭代，出口处的 `invariant ∧ ¬cond` 必须能直接推出 `ensures`。
2. **溢出也要证明**。加法不变量常见写法：把上界写成与循环变量线性相关，
   这样才归纳得动：

   ```rust
   while i < n
       invariant i <= n, n < 1000,
       invariant s == sum_to(i as nat),
       invariant s <= i * 1000,   // s+i <= i*1000+1000 = (i+1)*1000，归纳成立
       decreases n - i,
   ```

   常量上界（`s <= 1_000_000`）反而证不出来，因为它不是归纳不变的。
3. **递归 spec fn 要显式展开**：`assert(s == sum_to(i as nat)) by { reveal(sum_to); };`
4. **用视图 `@` 描述数据**：`v@` 是 `Seq<u32>`，"没找到"写成
   `forall|j: int| 0 <= j < v@.len() ==> v@[j] != key`。
5. **`decreases` 是终止性证明**，循环和递归都要写；漏了会被拒。
6. 证不动时先缩范围：`--verify-function` 只盯一个函数，`--time` 看是谁慢，
   再 `--rlimit` 加预算。

## 踩坑记录（本次安装实测）

- 发行包是 adhoc 签名的，二进制只有 `com.apple.provenance` 属性、没有 quarantine，
  无需 `macos_allow_gatekeeper.sh`；若用浏览器下载后解压出现拦截，再跑该脚本。
- `cargo verus verify` 会去 crates.io 拉 `vstd` 源码并**先把 vstd 自己验一遍**
  （约 2368 个证明，17s 左右），第一次慢是正常的。
- 单文件模式下 `use vstd::prelude::*;` 必须放在 `verus!` 外面。
- 例子 `examples/verus/02-loops.rs` 的 `s <= i * 1000` 不是装饰：去掉就报溢出。

## 与 clippy / ohmyrust gate 共存

Verus 代码先过 rustc 再验证，所以 `cargo clippy -- -D warnings` 的意见照样要听。
本次实测被 gate 挡下来的三条（都很典型）：

| clippy 规则 | 改法 |
|---|---|
| `ptr_arg`：`&Vec<T>` 参数 | 改 `&[T]`；`v@` 对切片同样给出 `Seq<T>`，规范不用改 |
| `assign_op_pattern`：`i = i + 1` | 改 `i += 1`（Verus 支持复合赋值） |
| `manual_abs_diff` / `manual_min`：手搓标准库已有函数 | 换个真正需要契约的函数，或 `#[allow(..., reason = "...")]` |

Verus 仓库自己的 `[lints]` 里 `allow_attributes_without_reason = "deny"`，所以
`#[allow]` 必须带 `reason`。能改代码就别豁免。

## CI

macOS runner（arm64）可直接跑；Linux runner 需 `x86_64`。最小步骤：

```yaml
- run: scripts/install-verus.sh --root .
- run: bin/verus --crate-type=lib examples/verus/01-basics.rs
- run: cd examples/verus/cargo-lib && PATH="$GITHUB_WORKSPACE/bin:$PATH" cargo verus verify
```
