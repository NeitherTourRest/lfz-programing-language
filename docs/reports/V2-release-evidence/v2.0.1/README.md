# v2.0.1 发布证据（dist 切换 + 全局安装同步）

> 执行：release-manager ｜ 日期：2026-12-07 ｜ 分支 `v2-language-identity`
> 发布物来源：**候选 04 冻结文件** `Temp/V2/candidate-04/lfz.exe`（1,485,824 B，SHA-256 `E53AB45077573630E371FBC21CA70CAF47CEB4A5EAD80C9A1091ED2E477349D2`，`--version=lfz 2.0.1`）。
> **不重建**：clean 构建 SHA 不可复现（MSVC 链接器 PE 时间戳/调试 GUID，见 `Temp/V2/candidate-04/evidence.md` §3.1 与 tooling-dev ADR `[2026-12-07 22:15]`）；本轮只复制冻结文件，不重新编译。

## 1. dist 切换（`dist/` 为 gitignore，本地交付物）

| 项 | 值 |
|---|---|
| `dist/lfz.exe` 字节数 | **1,485,824** |
| `dist/lfz.exe` SHA-256 | **`E53AB45077573630E371FBC21CA70CAF47CEB4A5EAD80C9A1091ED2E477349D2`**（= 候选 04） |
| `dist\lfz.exe --version` | **`lfz 2.0.1`**（exit 0） |
| 旧 v2.0.0 归档 | `dist/archive/lfz-v2.0.0.exe`，1,488,384 B，SHA-256 `7088DB021FD0AB048C013702F5D50788787DDFE27E939BB35BBFC5F3225FBD39`（原 `dist/lfz.exe` 字节原样保存） |

## 2. dist 黑盒复跑（`lfz test --json`）

```bat
cmd /c "dist\lfz.exe test --json > docs\reports\V2-release-evidence\v2.0.1\dist-test.json 2> ...dist-test.stderr.txt"
```

| 项 | 值 |
|---|---|
| exit | 0 |
| 汇总 | `{"ok":true,"total":248,"passed":248,"failed":0,"errored":0}` |
| `dist-test.json` | 25,269 B，SHA-256 `98884AC41E8C2BABB774BF83D047B77148B040079CC77A4D6158165945D33ABF` |
| 与 golden | 与 `tests/evidence/2026-12-07-runner-fix/run-01.json` **逐字节相同** |
| stderr | 0 字节 |

（PS 5.1 的 `>` 重定向会写 UTF-16LE 造成假字节，故用 `cmd /c` 抓取，口径见 tooling-dev ADR `[2026-12-07 21:20]` 决策 3。）

## 3. 全局 PATH 安装同步

| 项 | 值 |
|---|---|
| 安装位置 | `C:\Users\19170\AppData\Local\Programs\lfz\lfz.exe`（PATH 中的 `lfz`；`Get-Command lfz` 唯一命中） |
| 覆盖前 | 1,488,384 B，SHA-256 `7088DB02…FBD39`（v2.0.0）→ 先核 SHA 再覆盖 |
| 覆盖后 | 1,485,824 B，SHA-256 `E53AB450…49D2`（= dist = 候选 04，字节相同） |
| `lfz --version` | **`lfz 2.0.1`** |

## 4. 复现命令

```powershell
(Get-Item dist\lfz.exe).Length
(Get-FileHash dist\lfz.exe -Algorithm SHA256).Hash
dist\lfz.exe --version
(Get-FileHash 'C:\Users\19170\AppData\Local\Programs\lfz\lfz.exe' -Algorithm SHA256).Hash
lfz --version
```

完整电池（Rust 841/841、黑盒 248/248 ×2、CSV 56/56、sortviz 16/16、订单 15/15、4 演示）见冻结证据 `Temp/V2/candidate-04/evidence.md`（Temp 不入库）；dist 与候选 04 为同一字节文件，故候选证据对 dist 同样成立。
