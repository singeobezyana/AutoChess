# ohmyrust

零依赖的 Rust CLI（`edition = "2024"`，v0.5.0），定位是 **AI agent 的编译前护栏**：
环境体检、lint 闸门、24 条反模式规则、`./target` 清理、可审计的验证 receipt。
上游：https://github.com/agnogad/ohmyrust

它不是 clippy 的替代品：clippy 看代码风格，ohmyrust 看"agent 会不会把工程搞坏"——
重复包装器、膨胀的 target、跨 `.await` 持锁、生产代码里的 `.unwrap()`、虚假的"测试通过"。

## 安装与 skill

```bash
cargo install --path vendor/ohmyrust --locked   # 或 cargo install ohmyrust
ohmyrust --version
ohmyrust install --project <dir>                # 写 <dir>/.agents/skills/ohmyrust
ohmyrust install --mcp                          # 顺带配 MCP
```

`install` 支持的目标：`claude`、`codex`、`gemini`、`cursor`、`opencode`、`agents`、`copilot`。
本工程已经装好 `.agents/skills/ohmyrust`，DSH 会自动发现。

## 子命令全表

| 命令 | 作用 |
|---|---|
| `install` | 装 skill 包 / 配 MCP |
| `new <cli\|lib\|service\|workspace\|rune-gui\|gpui\|iced\|egui>` | 脚手架，自带 lint 配置 |
| `doctor` | 体检：工具链、RUSTC_WRAPPER 冲突（kache/sccache/cargo-steward）、Cargo.toml |
| `init` | 生成 `clippy.toml`、`[lints]`、`deny.toml`、CI、git hooks |
| `audit` | 24 条规则静态扫描，零编译；`--format sarif\|github`、`--changed`、`--strict` |
| `investigate` / `prescribe` / `improve` | 从命中项到证据、到处方、到验证的闭环 |
| `waive <RULE> --reason "..."` | 记录豁免到 `.ohmyrust/project.json`（有据可查，不是静默忽略） |
| `fix` | 自动修配置、fmt、clippy、wrapper 冲突 |
| `deps` / `timings` / `clean` | 依赖重复与公告、`cargo build --timings` 分析、target 体积清理 |
| `port` | 分析非 Rust 仓库，给迁移策略 |
| `gate` | 跑全部门禁（fmt/clippy/test），`--receipt` 出回执 |
| `inspect` | 读/比对 receipt |
| `mcp` | stdio MCP server 或写各类 harness 的 MCP 配置 |

退出码只有两种语义：**0 = 干净，2 = 有阻断问题**。

## 关键语义：degraded 不是通过

`gate` 在工具缺失时会把该步骤标成 `degraded`，而不是假装跑过了。
看到 `degraded` 就当"没验证"，别写进结论。同理 `doctor` 的 `Optional tooling` 段
只是告诉你装了什么，缺 kache/mold 之类不算失败。

## 24 条规则在查什么

分五层（与上游 tool matrix 一致）：

1. **构建缓存与 target 卫生** — wrapper 冲突、多 worktree、target 膨胀。
2. **内循环** — nextest / cranelift / bacon 之类的可用性，不进规则。
3. **惯用法与坑** — `unwrap_used`/`expect_used`/`panic` deny、`max-fn-params-bools = 0`、
   `await_holding_lock = "deny"`、`cast_*`、缺 `// SAFETY:`、缺 `reason = "..."`。
4. **移植** — 迁移中的 parity 检查缺失。
5. **crate 栈** — 该用 `thiserror`/`anyhow`/`tokio`/`serde` 的地方别手搓。

规则命中 ≠ 一定错；`waive` 的用途就是留下"为什么这次例外"的记录。

## 在本工程里的位置

三件套分工：

```
ohmyrust   → 工程卫生 / 交付证据（所有 Rust 代码）
verus      → 功能正确性（关键算法、契约）
anneal     → unsafe 边界 / UB（真 unsafe 代码）
```

典型串联：`ohmyrust doctor` 过环境 → `cargo test` + `verus` 过正确性 →
`ohmyrust gate --receipt` 出交付回执。CI 里可以直接用上游 Action：

```yaml
- uses: agnogad/ohmyrust@v0.5.0
  with:
    strict: "true"
    receipt: "true"
```

## 与本工程的已知状态

`ohmyrust doctor` 在本仓库输出 `status: OK`，其中 `cargo_anneal=yes (0.2.0-alpha.18)`、
`cargo_deny=yes`、`lld=yes`；`just`/`mold`/`nextest` 未装（可选）。
仓库根不是 cargo 项目（`rust project: false`），这是预期的：本仓库是工具与示例的容器，
真正的 crate 在 `examples/verus/cargo-lib/`。
