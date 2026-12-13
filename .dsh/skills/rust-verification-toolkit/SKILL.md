---
name: rust-verification-toolkit
description: >-
  Install, configure, and drive three Rust correctness tools — Verus (Rust
  exec/spec/proof verification over Z3), Anneal (Lean-backed MIR verifier for
  unsafe Rust), and ohmyrust (agent guardrail linter, lint gate, and receipts).
  Use when setting up any of the three in a project, when writing or debugging
  `verus!` proofs (loop invariants, reveals, postcondition failures), when
  scaffolding or running an Anneal request/spec/proof and reading its receipt,
  when running `ohmyrust doctor/init/audit/gate`, or when choosing which of the
  three fits a correctness goal.
---

# Rust 验证工具三件套

三件工具解决三个不同问题，别混用：

| 工具 | 回答的问题 | 需要什么 | 平台 |
|---|---|---|---|
| **Verus** | 这段 safe Rust 对所有输入都满足契约吗？ | `verus!` 宏 + `requires/ensures` | macOS / Linux，原生 |
| **Anneal** | 这段 **unsafe** Rust 会触发 UB 吗？契约成立吗？ | MIR + Lean 证明 + receipt | 验证仅 x86-64 Linux |
| **ohmyrust** | agent 写的 Rust 能不能进主干？（lint/反模式/闸门） | 零依赖 CLI | macOS / Linux |

一句话选型：功能正确性 → Verus；UB/unsafe 边界 → Anneal；工程卫生与交付证据 → ohmyrust。

## 安装（新工程或本工程重装）

脚本是自包含的，`--root` 指向工程根（缺省取 git 根，再退化到当前目录）：

```bash
scripts/install-verus.sh    --root <project>   # tools/verus + bin/verus + bin/cargo-verus
scripts/install-anneal.sh   --root <project>   # cargo-anneal + tools/anneal/{skills,linux}
scripts/install-ohmyrust.sh --root <project>   # ohmyrust + .agents/skills/ohmyrust
scripts/doctor.sh           --root <project>   # 体检，exit 0/2/3
```

装完必须看 doctor 的末行：`OK` / `DEGRADED`（可用但本机缺能力）/ `FAIL`。

## 日常三条命令

```bash
bin/verus --crate-type=lib examples/verus/01-basics.rs   # 单文件验证
(cd examples/verus/cargo-lib && cargo verus verify)      # cargo 项目验证
cargo anneal verify --request <request.json>             # 仅 x86-64 Linux
```

`--crate-type=lib` 不是可选项：没有 `main` 时 rustc 默认按 bin crate 处理，会报
`main function not found`。

## Verus 三条铁律

1. **所有验证代码写在 `verus! { ... }` 里**，且文件要 `use vstd::prelude::*;`。
2. **循环必须写 `invariant`，递归/循环必须写 `decreases`**。没有 invariant，验证器对
   循环出口一无所知，`ensures` 必然证不出来。
3. **规范里不能调用 `exec fn`**（报 `cannot call function ... with mode exec`）；
   要在规范里用就写成 `spec fn`。

证明卡住时的固定顺序：先看是不是缺 invariant → 再 `assert(...) by { reveal(f); }`
展开递归 spec fn → 再放宽 `--rlimit`。详见 `references/verus.md`。

## Anneal 的能力边界（先看这条再动手）

`cargo anneal verify` 与 `cargo anneal setup` **只在 x86-64 Linux + glibc 上工作**；
macOS 上会 fail-closed。实测 macOS 可用的只有 `init`、`skill`、`inspect`；
`shard-plan` 也会失败（它要 `setup` 装的 `anneal-rustc-capture`）。

所以在 macOS 上正确的做法是：本地写 spec/proof，用 `tools/anneal/linux/run.sh`
在 linux/amd64 容器里跑 verify，或交给 `.github/workflows/verify.yml`。
`cargo anneal inspect <receipt.json>` 是纯离线校验，任何平台都能审 receipt。

Alpha 现实：目前只覆盖无指针的标量 MIR（Profile v1），Profile v2 的实验语义才加
引用/裸指针/Vec/Option。被拒绝的构造是**显式 fail-closed**，不是"通过"。
详见 `references/anneal.md`。

## ohmyrust 用法

```bash
ohmyrust doctor <project>      # 体检：工具链、RUSTC_WRAPPER 冲突、Cargo.toml
ohmyrust init --cwd <project>  # 生成 clippy.toml / [lints] / deny.toml / CI / hooks
ohmyrust audit --cwd <project> --format github   # 24 条规则静态扫描，零编译
ohmyrust gate  --cwd <project> --receipt         # fmt+clippy+test 闸门，退出码 0/2
```

退出码统一：`0` 干净、`2` 有阻断问题。`gate` 会把缺失的工具标成 `degraded` 而不是
假装通过——这条语义别绕过。详见 `references/ohmyrust.md`。

## 本工程约定

```
bin/                 verus / cargo-verus / doctor.sh 启动器
tools/verus/         解压的 Verus 发行版（不入库）
tools/anneal/        vendored 的 anneal skills + linux 容器 harness
examples/verus/      单文件例子 01–03 + cargo-lib（cargo verus 工程）
examples/anneal/     init --standalone 生成的 lib.rs/request.json/Spec.lean/Proof.lean
.dsh/skills/         本 skill（DSH 项目级 skill 根）
.agents/skills/      ohmyrust 自带 skill（ohmyrust install --project 写入）
```

改工具版本时只改 `scripts/install-*.sh` 顶部的 `VERUS_VERSION` /
`CARGO_ANNEAL_VERSION`，然后重跑脚本；`tools/verus/version.json` 与
`cargo-lib/Cargo.toml` 里的 `vstd` 精确版本必须同时对齐。

## 参考

- `references/verus.md` — 安装原理、file/cargo 两种模式、flag 表、报错→修法对照、证明技巧、CI
- `references/anneal.md` — request.json 结构、scope/receipt/inspect、Profile v1/v2 边界、容器 harness
- `references/ohmyrust.md` — 子命令全表、24 规则、gate/receipt、MCP、与另两者的分工
