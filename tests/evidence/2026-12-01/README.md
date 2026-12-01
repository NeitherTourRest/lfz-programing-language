# 2026-12-01 黑盒测试证据（Windows）

> 采集日期: 2026-12-01 ｜ 采集/入库: team-lead 采日志，test-engineer 入库并校验 ｜ 对应报告: `tests/REPORT.md` §0

| 文件 | 命令 | 被测二进制 | 结果 |
|---|---|---|---|
| `windows-dist-blackbox.txt` | `dist\lfz.exe test` | `dist/lfz.exe`，1,137,664 B，SHA256 `f0d483f7a0cbf2d9c45da5bd684327f8ac177ac4c2378e23230eba86d29a4ed9`（**冻结候选**） | **182 PASS / 0 FAIL / 0 ERROR，exit 0** |
| `windows-target-blackbox.txt` | `target\release\lfz.exe test` | `target/release/lfz.exe`，1,137,664 B，SHA256 `8ea99713bad25dd9f483d436326dca743bc17183012fe3e615382d85296aea6c`（**同源码重建产物，非冻结候选字节**） | **182 PASS / 0 FAIL / 0 ERROR，exit 0** |

## 来源与处理（透明度声明）

- 原始日志由 team-lead 采集为 `Temp/lead-verify-blackbox.txt`、`Temp/lead-verify-blackbox-newbuild.txt`；`Temp/` 被 `.gitignore` 忽略，故复制入库以防证据随提交丢失（原始文件仍保留在 `Temp/` 供比对）。
- 原始日志为 **UTF-16LE + BOM**（PowerShell 5.1 `>` 重定向的产物）。其中**汇总行的中文在生成时即按 GBK 控制台解码，已呈乱码且不可逆**；`PASS` 行、用例名与全部数字不受影响。
- 本目录两份文件是原始日志的**逐字符忠实副本**：仅做编码转换（UTF-16LE → UTF-8 无 BOM），未增删改任何字符。校验方式为解码后 `-ceq` 全串比较，结果 `True`（字符数 6,688 / 6,711）。
- 入库后复核：每份文件含 `^PASS` **182** 行、`^FAIL` **0** 行、`^ERROR` **0** 行。
- 规范汇总行（以 UTF-8 正常显示，另见 `tests/REPORT.md` §0.1）：
  `汇总：共 182 个用例，通过 182，失败 0，错误 0`
- Linux（WSL2 Ubuntu 24.04.1，rustc/cargo 1.100.1）侧证据见 `docs/reports/linux-compatibility-evidence/`：同一源码在 Linux 重新构建后 `./target/release/lfz test` → 182/182 PASS，exit 0；功能结论一致，但二进制字节与 Windows 候选不同。

## 文件 SHA256

| 文件 | SHA256 | 大小 |
|---|---|---|
| `windows-dist-blackbox.txt` | `6702c06f3d2bf2307def96088869c3e40d6942b38aff0c1422b03c1edddc2882` | 6,802 B |
| `windows-target-blackbox.txt` | `ecc0302eda27e8ccfab4230d3130a347ab39ab22ee2692283a866c85f68497ff` | 6,825 B |

## 复现

在仓库根目录（Windows PowerShell）：

```powershell
dist\lfz.exe test              # 冻结候选，应为 182 PASS / 0 FAIL / 0 ERROR
target\release\lfz.exe test    # 同源码重建产物
echo $LASTEXITCODE             # → 0
```

> 注：控制台若为 GBK 代码页，汇总行的中文汉字可能显示为乱码，**数字与判定不受影响**；判定以退出码与 `PASS/FAIL/ERROR` 行数为准。
