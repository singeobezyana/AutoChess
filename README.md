# 五行自走棋（Wuxing Auto-Chess）— 纯 Rust + Bevy 3D

一款纯 Rust 开发的 3D 自走棋游戏工程，采用 **Bevy 0.15 ECS** 架构，将《魔兽争霸 III》战斗数学（非线性护甲、力/敏/智三围、光环叠加、单槽法球）与 **五行生克、元素 TD 二元衍生羁绊、六边形相生阵法** 深度融合；同时内置 **Verus / Anneal / ohmyrust** Rust 正确性验证与工程质量三件套。

> 详细游玩教程、棋子/装备/羁绊全图鉴与联机协议说明，请阅读 **[用户指南（USER_GUIDE.md）](./USER_GUIDE.md)**。

---

## 1. 核心功能与架构

### 1.1 Cargo Workspace 三层解耦

```mermaid
flowchart LR
    Assets["assets/data/*.ron<br/>(棋子 / 装备 / 关卡)"] --> Core["game_core<br/>(纯逻辑 / 确定性 ECS 内核)"]
    Core --> Client["game_client<br/>(Bevy 0.15 3D 表现层 + HUD)"]
    Core --> Server["game_server<br/>(无头 8 人 PVP 权威对战服)"]
```

* **`crates/game_core`（纯逻辑 / 确定性内核）**：仅依赖 `bevy_ecs`，零渲染与音频依赖。
  * **比特级确定性**：20Hz（50ms）固定逻辑帧 + `fixed::I32F32` 定点数 + `ChaCha8Rng` 可序列化伪随机 + `BTreeMap`/`BTreeSet` 有序遍历，跨平台同种子事件流 100% 一致。
  * **War3 战斗数学**：非线性护甲（正护甲 `1/(1+0.06A)`、负护甲 `2-0.94^|A|`）、力/敏/智三围与主属性加成、每 5 帧光环扫描（同源互斥取最高、异源叠加）、单主法球槽位（腐蚀/霜冻/烈焰/噬魂）。
  * **五行攻防与阵法**：金/木/水/火/土/混沌 6×5 攻防克制与 5 种战术特效；`hexx` 六边形邻格检测 `金→水→木→火→土→金` 相生连线（普攻/施法为下家充能 +3 蓝、每条入边 +5% 增伤），5 元素成链触发 **五行轮转**（混沌攻击 + 15% 全属性）。
  * **元素 TD 羁绊、人物特质与肉鸽耐玩体系（v0.1）**：纯色 2/4/6 羁绊 + 5 种二元衍生羁绊（玄冰/天雷/熔岩/剧毒/玄铁）；5 种基础灵珠合成 15 件高阶装备（$C_5^2 + 5 = 15$）；**16 名英雄独立人物特质（`HeroTrait`）+ 称号背景**（如焚天火凤涅槃重生、锐金剑圣首击必暴、山丘之王天神下凡）；**9 种五行天命三选一肉鸽赐福（`BlessingId`）** 与通关后解锁的 **无尽试炼（R9+）**。
* **`crates/game_client`（Bevy 3D 表现层 v0.1）**：3D 六边形神殿竞技场、玩家下方/敌方上方直观对攻朝向、精致关节化 War3 英雄建模 + 3D 头像铭牌血/蓝/护盾条、轨道相机、相生阵法光束与 3D 战斗特效；内置 **16 张 512×512 英雄立绘**（覆盖商店、检查器、棋子池图鉴与 3D 战旗）、**备战/战斗双循环 BGM + 10 种战斗/交互音效（`[M]` 一键静音）**、**5 语言实时切换（中/英/法/日/俄）** 与 **3 套全场景主题切换（玄夜黑金 / 青玉水墨 / 赤焰熔炉）**。
* **`crates/game_server`（无头权威 PVP 服）**：复用 `game_core` 运行 8 人匹配与并行战斗结算，支持 `--simulate-match` 离线 8 人模拟压测与 `--listen 127.0.0.1:7878` 实时 TCP JSON 协议服务。
* **`assets/`（数据与美术音频资源）**：`assets/data/`（`units.ron`、`items.ron`、`waves.ron`）、`assets/portraits/`（16 名英雄立绘）、`assets/audio/`（备战/战斗 BGM 与 10 种音效 WAV）。

---

## 2. 快速开始

### 2.1 运行游戏与服务端

```bash
# 1. 启动 3D 客户端（单机肉鸽 PVE，8 关五行试炼）
cargo run -p game_client

# 2. 运行无头 8 人 PVP 权威服务端模拟赛
cargo run -p game_server -- --simulate-match

# 3. 启动无头权威 PVP 监听服（默认 127.0.0.1:7878）
cargo run -p game_server -- --listen 127.0.0.1:7878
```

### 2.2 常用质量检查与验证命令

```bash
make gate-workspace   # 自走棋 Workspace 全量闸门：ohmyrust audit --strict + clippy -D warnings + cargo test
make audit-workspace  # 仅运行自走棋 Workspace 的 ohmyrust 24 项静态审计
make doctor           # 体检 Rust 验证三件套（Verus / Anneal / ohmyrust）
make verify           # 运行 Verus 示例与 cargo-lib 形式化证明 + 单测 + 体检
```

---

## 3. 目录结构

```text
crates/
  game_core/                 纯逻辑与确定性战斗内核（combat/{mod,types,fsm,actions,spells}、blessings、damage、elements、formation、economy 等）
  game_client/               Bevy 0.15 3D 客户端（audio、portraits、i18n、theme、state、scene/{board,piece_builder,visuals}、ui/{mod,actions,refresh,codex,blessing_modal}）
  game_server/               无头 8 人 PVP 权威服务端
assets/
  data/                      RON 配置文件（units.ron、items.ron、waves.ron）
  portraits/                 16 名英雄 512×512 PNG 立绘（商店 / 检查器 / 图鉴 / 3D 血条铭牌）
  audio/                     备战 & 战斗循环 BGM + 10 种 UI/战斗 SFX WAV 与清单
clippy.toml                  BeautifulRust / ohmyrust Clippy 规则配置
Makefile                     游戏闸门与验证三件套统一入口
USER_GUIDE.md                玩家与开发者用户指南（启动、操作、图鉴与机制详解）
bin/                         verus / cargo-verus / doctor.sh 启动器
tools/
  anneal/                    Anneal Linux 容器 harness 与技能
  audio/                     generate_audio.py（本地合成）与 generate_lyria_bgm.mjs（Google Lyria RealTime BGM 生成器）
  examples/verus/            Verus 单文件示例 01–03 与 cargo-lib 工程
  examples/anneal/scalar/    Anneal 独立 MIR 证明示例
  verus/                     Verus 发行版（.gitignore）
.dsh/skills/                 项目级 rust-verification-toolkit 复用技能
.agents/skills/ohmyrust/     ohmyrust Agent 护栏技能
.github/workflows/verify.yml CI（Linux 跑 Anneal，macOS 跑 Verus）
```

---

## 4. Rust 工程质量与验证工具三件套

本工程在 `[workspace.lints]`（[Cargo.toml](./Cargo.toml)）中默认启用 `unsafe_code = "deny"`、`unwrap_used = "deny"`、`expect_used = "deny"`、`await_holding_lock = "deny"`，并集成了三层互补的 Rust 正确性工具：

| 工具 | 定位 | 版本 | macOS arm64 状态 | 常用命令 |
| --- | --- | --- | --- | --- |
| **[Verus](https://verus-lang.github.io/verus/guide/overview.html)** | Rust 全功能形式化验证（Z3） | `0.2026.12.06.d8ac11a` | 原生可用 | `make verus` / `make verus-cargo` |
| **[Anneal](https://github.com/google/anneal)** | `unsafe` Rust 的 MIR 级 Lean 验证 | `0.2.0-alpha.18` | CLI 可用；`verify` 仅 x86-64 Linux | `cargo anneal inspect <receipt>` / `make anneal-linux` |
| **[ohmyrust](https://github.com/agnogad/ohmyrust)** | 工程护栏：24 条静态审计、lint 闸门与回执 | `v0.5.0` | 原生可用 | `make audit-workspace` / `make gate-workspace` / `make gate` |

### 4.1 关键约束与使用要点

* **Verus 工具链锁定**：发行包不含 `rustc`，必须安装 `tools/verus/version.json` 中记录的精确 toolchain 版本（`make install-verus` 会自动读取并安装）。单文件验证需加 `--crate-type=lib`；Cargo 模式需将 `bin/` 加入 `PATH`。
* **Anneal 平台边界**：`cargo anneal setup/verify` 仅支持 **x86-64 Linux + glibc**；macOS 上仅可运行 `init`/`skill`/`inspect`，完整验证需通过 `make anneal-linux`（Docker/Colima 容器）或 GitHub Actions CI（`.github/workflows/verify.yml`）。alpha 仅覆盖无指针标量 MIR，超出范围会 fail-closed 拒绝。
* **ohmyrust 闸门**：退出码 `0` 表示通过，`2` 表示阻断。`degraded` 代表环境缺少部分可选工具，不应视为完全通过；规则豁免需通过 `ohmyrust waive RULE --reason "..."` 留档。
* **Skill 同步**：项目内置 `.dsh/skills/rust-verification-toolkit/`，可执行 `make skill-sync` 同步至 `~/.agents/skills/` 供其他工程复用。

### 4.2 常见问题速查

| 现象 | 处理方式 |
| --- | --- |
| `required rust toolchain ... not found` | 执行 `make install-verus` 补装锁定版本的 toolchain |
| `main function not found in crate` | 为 `bin/verus` 添加 `--crate-type=lib` |
| `cargo anneal setup` 报 Linux 平台要求 | 改用 `make anneal-linux` 或在 x86-64 Linux / CI 运行 |
| `ohmyrust gate` 提示 `degraded` | 按提示补装缺失工具；日常自走棋代码检查优先跑 `make gate-workspace` |
