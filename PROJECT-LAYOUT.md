# LFZ 项目布局说明（收拢后）

> 最后更新：2026-12-06 ｜ 维护：release-manager
> 本文件说明“单一工作区 + GitHub 留底”后的目录与分支布局，避免再出现多 worktree / 多临时目录的混淆。

## 1. 唯一工作区

- **唯一工作区 = 本目录**（父目录 `lfz-programing language design`）。
- 原并列 worktree `Temp/t30-csv-agent-guard` 已通过 `git worktree remove` 注销（Git 侧已无该 worktree）；其物理目录现为空目录，因用户终端进程占用句柄暂未删除，待关闭终端后删除。
- `git worktree list` 应只列出本目录。

## 2. 分支与标签

| 引用 | 位置 | 说明 |
|---|---|---|
| `v2-language-identity`（当前分支） | HEAD = 收拢后的文档提交 | **V2 语言身份迭代**，交付主线 |
| tag `v2.0.0` | 对象 `2a74af32…c9de` → commit `e9b4519` | V2.0.0 发布锚点（tag 之后另有回执/文档提交） |
| `main` | `216241f` | T29 历史主线 + 保存的 T30 主目录团队记录 |
| `t30-csv-agent-guard` | `448e6ba` | T30 迭代历史分支 |
| `codex/t27-find-index` | `1427ce4` | 早期 T27 历史分支 |
| tag `v1.4.0` | 对象 `8e100317…` → commit `448e6ba` | T30 发布，**未移动/未重打** |

- 所有分支与标签均已推送到 GitHub `origin`（`NeitherTourRest/lfz-programing-language`）留底。
- `v2-language-identity` 在 `v2.0.0` 之后还有 post-tag 回执与文档同步提交（tag 不随之移动）。

## 3. `dist/` 发布物（不入库，随工作区保留）

| 路径 | 内容 | SHA-256 |
|---|---|---|
| `dist/lfz.exe` | **V2.0.0 当前发布物**（候选02） | `7088DB02…FBD39`（1,488,384 B，`lfz 2.0.0`） |
| `dist/test.lfz` | 用户示例脚本 | — |
| `dist/archive/lfz-t29.exe` | T29 旧发布物 | `F0D483F7…9A4ED9`（1,137,664 B） |
| `dist/archive/lfz-v1.4.0.exe` | T30 旧发布物 | `E7C2CD40…A8194`（1,209,344 B） |
| `dist/evidence/` | 最终摘要证据：`final-tables.md`、`final-README.md`、`R304-stability.json`、`docs-compare.txt`、`skill-transcript-candidate-02.txt` | — |

- `dist/` 被 `.gitignore` 忽略，**不提交**；需要时由候选二进制复制或重新构建。
- 验收命令：`dist\lfz.exe --version` 应输出 `lfz 2.0.0`；`dist\lfz.exe run dist\test.lfz` 应正常运行。

## 4. `Temp/` 与 `target/` 策略

- `Temp/`、`target/` 均为**可重建的本地临时/构建产物**，不入库。
- 收拢后父 `Temp/` 仅剩被占用的空目录 `t30-csv-agent-guard`，其余旧草稿与工具链已清理；`target/` 已删除。
- 重建：在项目根执行 `cargo build --release`（Rust 1.90 / MSVC；`--offline` 视依赖缓存）；测试用 `dist\lfz.exe test --json` 等。
- 建议今后临时件仍放 `Temp/`（已被忽略），完成即清，避免再次累积数 GB。

## 5. 源码与文档（入库，勿删）

`src/`、`tests/`、`docs/`、`app/`、`benchmarks/`、`.opencode/` 以及根目录的 `README.md`、`Cargo.toml`、`Cargo.lock` 等均为已提交交付物，受 Git 管理，**不得清理**。

## 6. GitHub 留底

- 远端：`https://github.com/NeitherTourRest/lfz-programing-language.git`
- 分支：`main`、`v2-language-identity`、`t30-csv-agent-guard`、`codex/t27-find-index`
- 标签：`v0.1.0` … `v1.4.0`、`v2.0.0`
- 核验：`git ls-remote --heads origin`、`git ls-remote --tags origin`

## 7. 常用核验

```text
git status --short          # 应为空（dist/Temp 为忽略项）
git worktree list           # 应只有本目录
git rev-parse v2.0.0        # 2a74af32bd9a32b76ed2a4156ea61ab85943c9de
dist\lfz.exe --version      # lfz 2.0.0
```
