# sortviz golden（固定期望输出）

本目录保存 `app/sortviz.lfz` 的**逐字节**期望 stdout，供 `app/verify_sortviz.py` 比对。
所有文件为 UTF-8、LF 行尾，并在 `app/.gitattributes` 中以 `-text` 固定，避免
`core.autocrlf` 改写。

## v2/ —— 当前基准（LFZ v2.0.0）

| 文件 | 输入 | stdout SHA-256 | 字节 |
|---|---|---|---|
| `default.stdout` | `lfz run app/sortviz.lfz` | `098c6f8904a8c33318a653aa17766d2dfbe98c6dd96fdf2dc359bfa6d4681a79` | 4152 |
| `custom.stdout` | `lfz run app/sortviz.lfz -- --small 4 --big 30 --seed 7 --no-frames` | `88b11430b17b3e2fd214589dfcdb7c0bed201774dd26f70ef27568f168f65531` | 1654 |

来源（当前绑定）：**V2.0.0 发布物** `dist/lfz.exe`（1,488,384 B，`lfz 2.0.0`），
SHA-256 `7088db021fd0ab048c013702f5d50788787ddfe27e939bb35bbfc5f3225fbd39`。
首次采集于 V2 候选 01（`fa351b1d3f0543d5cf478e2aad087b4070722ac9403a2e2106d55aa1619a1552`，
当时路径 `Temp/V2/candidate-01`，已随发布清理删除）；候选 02/发布物实跑 **逐字节相同**，
故未重录 golden，只在 manifest 增加 `candidate_sha256_previous`。
应用源 `app/sortviz.lfz` 当时 SHA-256（CRLF→LF 归一，与仓库 blob 一致）
`235cd338361ef3bd12a9cb55a43e3b4f67406bc021a38480c3febb85f7031f1a`。
完整绑定见 `v2/manifest.json`（由 `verify_sortviz.py --record-golden` 生成）。

**为什么与 v1 不同**：v1 的 `;;` 是“全量变量快照”，v2 已废止；v2 的 `;` 只记录
“范围内的数据写入”，不能用来打印已有的配置变量。应用改为 6 行显式 `print`，
因此**前 6 行输出有意变化**（`NAME ： 值` → `NAME: 值`），第 7 行起与 v1.3.0
旧应用逐字节相同。

**更新规则**：只有经评审的有意输出变更才允许重建：
`python -B app/verify_sortviz.py --record-golden --output <新路径>`；
普通自检只读 golden，绝不覆盖。

## v1/ —— 历史留档（不再参与 V2 通过条件）

`default.stdout` 是 v1 `;;` 输出形态的历史证据，SHA-256
`12e40cbd5d6f46f2cc70d729beaa6e55d5e1a41d614b9e98b5fe961aaef31358`（4170 字节）。

采集方式：`git show v1.3.0:app/sortviz.lfz`（LF 字节，SHA-256
`5820cbc689f1847bf1a005a751c9ea0193a09a86298ec520e567e41748717c2a`）+
`dist/lfz.exe`（LFZ v1.4.0，SHA-256
`e7c2cd40cfb721113cc5e33d4956ef2c46e31beab70fbcc2b3c3d2264cea8194`）。

**边界**：原 11 项自检要求 LFZ 1.0.1 旧解释器（SHA-256 `149b184e…`），本机无该副本，
所以这不是旧自检报告的复现，只是 v1 `;;` 输出的一次新采集，用于证明 V2 变化的
范围（只有前 6 行）。V2 下**不再**要求输出与它相等；`verify_sortviz.py
--legacy-v1-exe` 仅用于复跑这份留档。

**当前路径**：`dist/lfz.exe` 已是 V2.0.0；v1.4.0 旧二进制归档在
`dist/archive/lfz-v1.4.0.exe`（`e7c2cd40…8194`）。`verify_sortviz.py` 在归档存在时
自动用它复跑 V1（`--no-legacy-v1` 可跳过），并校验 SHA 必须是 v1.4.0，因此不能用
V2 二进制冒充 V1。
