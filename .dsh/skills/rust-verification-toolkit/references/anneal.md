# Anneal

用 Lean 4 检查 Rust MIR 的形式化验证器，目标是 **unsafe Rust 的 UB 自由性 + 开发者自定义契约**。
它把「找证明」和「验证明」分开：义务用 Lean 陈述，小内核复核。当前是 alpha（0.2.0-alpha.18）。
上游：https://github.com/google/anneal

## 平台红线

| 能力 | 要求 |
|---|---|
| `cargo anneal verify`（真正验证） | **x86-64 Linux + glibc**（如 Ubuntu 24.04） |
| `cargo anneal setup`（下载 pin 的工具链） | 同上；macOS 上报 `the downloadable alpha toolchain requires x86-64 Linux with glibc` |
| `init` / `skill` / `inspect` | 任何平台（`inspect` 是纯离线 receipt 校验） |
| `shard-plan` | 需要 `anneal-rustc-capture`，即仍需先 `setup` → 实际也只在 Linux 可用 |

macOS 上不要浪费时间调 `setup`。三条可行路径：

1. 容器（本工程已备好）：`tools/anneal/linux/run.sh`
2. 任意 Linux x86-64 机器：`cargo install --locked cargo-anneal --version 0.2.0-alpha.18 && cargo anneal setup`
3. CI：`.github/workflows/verify.yml` 在 `ubuntu-24.04` 上跑

容器方案在 Apple Silicon 上是 `--platform linux/amd64`（QEMU 模拟），能跑但慢；
首次 `docker build` 会把 pinned 工具链烘进镜像，之后 `verify` 不需要联网。

```bash
brew install colima docker && colima start --vm-type vz --cpu 4 --memory 8
tools/anneal/linux/run.sh                       # 验证 examples/anneal/scalar
tools/anneal/linux/run.sh inspect <receipt.json> # 离线审 receipt（也可本机跑）
```

## 四件产物

```bash
cargo anneal init --standalone --proof-dir examples/anneal/scalar
```

生成（本仓库已生成，可直接读）：

| 文件 | 角色 |
|---|---|
| `lib.rs` | 被测程序，`pub fn zero() -> u64 { 0 }` |
| `request.json` | 配置：编译输入 + scope + 证明模块映射 |
| `Spec.lean` | 规范：`returnsZero` 把「返回 0」写成 Lean 命题 |
| `Proof.lean` | 证明：构造 MIR 语义上的执行，交给 `wellFormed_and_spec_of_wp` |

`request.json` 结构（schema_version 1）：

```json
{
  "schema_version": 1,
  "compilation": {
    "source_root": ".", "crate_root": "lib.rs",
    "crate_name": "scalar", "source_files": ["lib.rs"]
  },
  "scope": { "kind": "selected_unit", "roots": ["zero"] },
  "proof": {
    "source_root": ".",
    "sources": [
      { "module": "Spec",  "path": "Spec.lean",  "role": "specification" },
      { "module": "Proof", "path": "Proof.lean", "role": "proof" }
    ]
  }
}
```

- `scope.kind`：`selected_unit`（`roots` 列函数路径，泛型用 `instantiations` 给具体化参数）
  或 `crate`（整 crate，可配 `excluded_traits` 排除 `Debug`/`Display`/`Error` 的本地 impl）。
- `role`：`specification` 只能用声明式语法，`proof` 才允许 tactic；两者隔离是安全边界的一部分。
- 有 `Cargo.toml` 时可用 `--manifest-path <Cargo.toml> --proof-dir <dir>` 自动构造 request，
  但它会 fail-closed 拒绝 `.cargo/config` 里的 `[build]`/`[target]`/`[env]` 等会改变编译行为的表。

## 退出码与 receipt

| 退出码 | 含义 |
|---|---|
| 0 | 验证通过（受 taint 影响时状态是 `tainted_*_verified`） |
| 1 | 验证失败（`proof_failed`，含 heartbeat/递归深度超限） |
| 2 | 工具/环境错误（`tool_failed`） |
| 3 | `--fast-check` 专用：跳过内核复核，仅开发用，永不返回 0 |

`--receipt-out <path>` 写 Receipt Schema v3（可审计、含输入摘要与 TCB 假设）。
`--format json` 直接吐 JSON；`--artifacts <dir>` 保留捕获的 Lean 程序便于调试
（`--overwrite-artifacts` 才能覆盖，且有严格的目录校验）。

审 receipt（离线，跨平台）：

```bash
cargo anneal inspect receipt.json \
  --allow-anneal-unstable=mir_ast,mir_semantics,refinement   # alpha 的 receipt 都会列这些
cargo anneal inspect --diff base.json head.json --no-regressions
cargo anneal inspect receipt.json --verify-artifacts <artifacts-dir>
```

## 语义范围：fail-closed 比"通过"更常见

被拒的构造会**显式报错**，不会悄悄放过。当前 Profile v1（默认，标量）：

- 支持：`bool`、`char`、整数（含 `isize/usize`）、`()`、`!`、`Ordering`、无字段枚举、
  无 `Drop` 的零变体枚举；标量赋值、`Goto`/`SwitchInt`/`Return`/`Unreachable`、
  直接 `Call`（同 crate、非泛型或已实例化）、基本 `Assert`（除零/溢出/越界）、
  `core::num` 的 unchecked/wrapping 运算。
- 拒绝：引用/裸指针/切片/数组/带字段结构体/带载荷枚举/浮点/泛型，字段投影、
  内联汇编、`Drop`、`use` 来源的调用、跨 crate 依赖（除 pinned `--extern`）。

Profile v2（实验）才加入借用切片、裸指针、`Option`/`Result`/`Vec`、元组、载荷枚举；
用了 v2 构造的整个程序都会切到 `UnitTheoremV2`，并带上"实验语义"假设。

`cargo anneal --help` 里还有一批 `--allow-*` 放宽开关。它们都遵守统一规则：
打印 `TAINTED` 横幅、写进 `taint_reasons`、把结论降级成 `tainted_*_verified`。
CI 里想"干净通过"就别加这些开关。

## 常用命令

```bash
cargo anneal --version
cargo anneal init --standalone --proof-dir <dir>   # 脚手架
cargo anneal init --manifest-path Cargo.toml        # 给现有 crate 挂 proof
cargo anneal verify --request <request.json> --receipt-out r.json
cargo anneal verify --manifest-path Cargo.toml --proof-dir proof/
cargo anneal verify --fast-check ...               # 内循环，exit 3
cargo anneal inspect <receipt.json>                # 离线审
cargo anneal shard-plan --request <request.json>   # 生成 CI 分片 DAG
cargo anneal skill cargo-anneal                    # 打印上游自带的 agent skill
```

上游还随 CLI 打包 4 个 agent skill：`cargo-anneal`、`spec-authoring`、`proof-scaling`、
`boundary-audit`。本工程已把它们 vendored 到 `tools/anneal/skills/*.SKILL.md`，
写 spec / 调证明规模 / 做边界审计前先读对应那份。

## 第一次改坏它（理解 fail-closed 的最快方式）

把 `examples/anneal/scalar/lib.rs` 的 `0` 改成 `1`，再 `verify`：
receipt 变为 `[FAIL]`、退出码 1。改回来即恢复。这是唯一能证明"验证器真的在看你的代码"
的实验，值得做一次。

## 已知限制（alpha）

- 未完成 TCB 独立审计，不能当作生产级 soundness 保证。
- `rustc` 与 `build.rs`/过程宏在沙箱外运行，非 Linux 主机或 `--allow-unsandboxed-elaboration`
  时隔离更弱。
- 只支持单 lib/bin target、无必需依赖的 crate。
- 上游自述 "not yet a trustworthy oracle for program correctness, but a useful oracle for
  program bugginess"。
