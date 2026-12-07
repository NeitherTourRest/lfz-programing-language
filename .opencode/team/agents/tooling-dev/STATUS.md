# tooling-dev — 工作状态
> 最后更新：2026-12-07（候选 04：版本升 2.0.1 + 完整电池）

## 当前状态
空闲可接单。**候选 04 已冻结**（v2.0.1 发布物）：`Temp/V2/candidate-04/lfz.exe`，1,485,824 B，SHA-256 `E53AB45077573630E371FBC21CA70CAF47CEB4A5EAD80C9A1091ED2E477349D2`，`--version=lfz 2.0.1`。完整电池全绿；`Cargo.toml`/`Cargo.lock` 仅 version 行改动（2.0.0→2.0.1），`src`/`tests` 零改动（HEAD `002dc2c`）。**发布/切 dist/打 tag/提交由 release-manager 执行；我未触碰 `dist/`、全局 PATH、tag，未提交、未 push。**

## 本轮（2026-12-07）候选 04：Cargo 版本升 2.0.1 + 重跑完整电池

### 1. 版本变更（唯一改动）
- `Cargo.toml:3` `version = "2.0.0"` → `"2.0.1"`（其余字段未动）。
- `Cargo.lock:7` 由 cargo 自动刷新为 `2.0.1`。
- `git diff --stat -- Cargo.toml Cargo.lock` = `2 files changed, 2 insertions(+), 2 deletions(-)`。

### 2. 构建（便携工具链 rustc/cargo 1.100.1 MSVC，`Temp/rust-toolchain/**`）
1. `cargo build --release --offline`（刷新 lock）exit 0，26.70s
2. `cargo clean -p lfz --release` → `cargo build --release --locked --offline` exit 0，29.42s（lib 4 条既有 warning，无新增）
3. 复制 → `Temp/V2/candidate-04/lfz.exe`；`--version` = **`lfz 2.0.1`**

### 3. 电池（全部候选 04）
| 项 | 结果 |
|---|---|
| `cargo test --release --offline` 并行 | **841/841** exit 0 |
| `cargo test --release --offline -- --test-threads=1` 串行 | **841/841** exit 0 |
| `lfz test --json` ×2 | **248/248**，两轮 25,269 B / `98884AC4…33ABF` 逐字节同，且**等于** golden `tests/evidence/2026-12-07-runner-fix/run-01.json` |
| T30 CSV | **56/56**，`SHA_UNCHANGED true`（pre/post `e53ab450…`） |
| sortviz | **16/16**（含 150 次自测、custom golden、V1 历史 golden、6 项坏参数拒绝） |
| 订单 | **15/15**，status completed |
| 演示 ×4 | 全 exit 0、stderr 0 B；tic_tac_toe(1/4/2/5/3)→`X 获胜！`；sortviz(1,654 B) ≡ `app/golden/v2/custom.stdout`；四个 stdout SHA 与候选 03 完全相同 |
| 源码不变性 | `git status --short -- src tests` **空**；仅 `Cargo.toml`/`Cargo.lock` 各 1 行 version |

### 4. 重要发现：构建字节不可复现（已披露）
同源码同参数三次 clean/增量构建得到三个 SHA（`A08B19B4…`、`E53AB450…`、`41FE57B5…`），其中两枚 clean 产物只差 **20 字节 / 5 段**（PE 头偏移 256 + 调试目录 GUID 区 1254384–1254399），`.text` 与业务数据完全相同 → MSVC 链接器时间戳/GUID。
**口径**：候选身份 = HEAD + version + 钉住的确切 SHA；不宣称「同源码重现同 SHA」；验收一律用冻结文件，verifier 不得自行重建后比 SHA。

## 进行中 / 阻塞
- 无阻塞。
- 待 release-manager：`dist/lfz.exe` ← 候选 04、打 tag（v2.0.1）、提交/推送；本机 v2.0.0 的 `dist/lfz.exe`（候选 02）与 tag 均未动。

## 本轮产出
- `Temp/V2/candidate-04/lfz.exe`（冻结候选，1,485,824 B / `E53AB450…49D2` / `lfz 2.0.1`）
- `Temp/V2/candidate-04/evidence.md`（含构建确定性披露）
- `Temp/V2/candidate-04/`：`cargo-build-release.log`、`cargo-test-{parallel,serial}.log`、`lfz-test-run-0{1,2}.json(.err)`、`csv56.log`+`csv56/report.json`、`sortviz-check.{log,json}`、`t30-orders.log`+`t30-orders/results.json`、`demo-*.out/.err`、`ttt-input.txt`
- `.opencode/team/DECISIONS.md`：ADR `[2026-12-07 22:15] [tooling-dev] 候选 04 冻结…`

## 下一步
1. release-manager 取候选 04（字节/SHA 见上）切 `dist/lfz.exe`、打 `v2.0.1` tag、提交（本轮的 `Cargo.toml`/`Cargo.lock` 版本行须一并提交）。
2. verifier 独立复跑时用 `cmd /c` 抓字节、`--expected-sha E53AB450…49D2`；勿重建二进制比 SHA。
3. 候选 03（`F240F434…8D16`，`lfz 2.0.0`）保留为历史，不再发布。

## 历史（保留引用）
- 候选 03：1,485,824 B / `F240F434…8D16` / `lfz 2.0.0`（841/841、248/248×2、56/56、16/16、15/15、4 演示 exit 0）。
- V2.0.0 候选 02：`7088db02…fbd39` / 1,488,384 B；tag `v2.0.0`。
- 经验：① `Temp/` 内构建，`RUSTUP_HOME/CARGO_HOME/CARGO_TARGET_DIR` 全指 `Temp/rust-toolchain`；② 候选构建前同步 `Cargo.lock`（改 version 必须先非 `--locked` 构建一次）；③ `lfz test` 必须在仓库根目录跑；④ **PS 5.1 `>` 写 UTF-16LE**，证据抓取用 `cmd /c`；⑤ `;` 调试日志永不进 `print` 捕获缓冲；⑥ **构建 SHA 不可复现**（PE 时间戳/GUID），用冻结文件而非重建。
