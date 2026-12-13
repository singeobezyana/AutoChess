SHELL := /bin/bash
ROOT  := $(shell pwd)
SKILL := $(ROOT)/.dsh/skills/rust-verification-toolkit
CASES := $(wildcard tools/examples/verus/[0-9]*.rs)
export PATH := $(ROOT)/bin:$(PATH)

.PHONY: help install install-verus install-anneal install-ohmyrust doctor \
        verus verus-cargo test anneal anneal-linux audit audit-workspace gate gate-workspace skill-sync verify clean

help: ## 列出所有目标
	@grep -hE '^[a-z-]+:.*?## ' $(MAKEFILE_LIST) | awk -F':.*?## ' '{printf "  \033[36m%-16s\033[0m %s\n", $$1, $$2}'

install: install-verus install-anneal install-ohmyrust ## 安装三件套（幂等）
install-verus: ## 安装/修复 Verus（tools/verus + bin 启动器 + pin 的 toolchain）
	$(SKILL)/scripts/install-verus.sh --root $(ROOT)
install-anneal: ## 安装 cargo-anneal，vendored skills 与 Linux 容器 harness
	$(SKILL)/scripts/install-anneal.sh --root $(ROOT)
install-ohmyrust: ## 安装 ohmyrust 与 .agents/skills/ohmyrust
	$(SKILL)/scripts/install-ohmyrust.sh --root $(ROOT)

doctor: ## 体检三件套（0=OK / 2=FAIL / 3=DEGRADED；DEGRADED 不算 make 失败）
	@bin/doctor.sh; code=$$?; if [ $$code -eq 3 ]; then \
	  echo "  (DEGRADED：本机缺某项能力，见上；make 视为成功)"; exit 0; fi; exit $$code

verus: ## 验证 tools/examples/verus 下的单文件例子
	@set -e; for f in $(CASES); do echo "== $$f"; bin/verus --crate-type=lib "$$f"; done

verus-cargo: ## 验证 cargo 工程的 Verus 证明
	cd tools/examples/verus/cargo-lib && cargo verus verify

test: ## 跑验证过的代码的普通单测
	cd tools/examples/verus/cargo-lib && cargo test

anneal: ## Anneal 在 macOS 上可用的部分（init/skill/inspect 等）
	@cargo anneal --version
	@echo "verify 需要 x86-64 Linux：make anneal-linux"

anneal-linux: ## 在 linux/amd64 容器里验证 tools/examples/anneal/scalar
	tools/anneal/linux/run.sh

audit: ## ohmyrust 静态扫描（24 条规则）
	ohmyrust audit --cwd tools/examples/verus/cargo-lib

audit-workspace: ## ohmyrust 静态扫描（五行自走棋 Workspace）
	ohmyrust audit --cwd . --exclude vendor,tools

gate: ## ohmyrust 交付闸门 + receipt
	ohmyrust gate --cwd tools/examples/verus/cargo-lib --receipt

gate-workspace: ## 五行自走棋 Workspace 全量质量闸门（audit + clippy + test）
	ohmyrust audit --cwd . --exclude vendor,tools --strict
	cargo clippy --workspace --all-targets -- -D warnings
	cargo test --workspace

skill-sync: ## 把项目 skill 同步到 ~/.agents/skills（全局复用）
	@mkdir -p $(HOME)/.agents/skills
	@rsync -a --delete $(SKILL)/ $(HOME)/.agents/skills/rust-verification-toolkit/
	@echo "synced → ~/.agents/skills/rust-verification-toolkit"

verify: verus verus-cargo test ## 全量：Verus 例子 + cargo 证明 + 单测
	@# doctor 在 macOS 上会因 Anneal 平台限制返回 3(DEGRADED)，这里不算失败
	@bin/doctor.sh || [ $$? -eq 3 ]

clean: ## 清理构建产物（保留工具安装）
	-cd tools/examples/verus/cargo-lib && cargo clean
