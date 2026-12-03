# T30 发布候选本机复跑证据（release-manager）

- 日期：2026-12-03 23:47 +08:00
- 分支：`t30-csv-agent-guard`（base `e09dfef`）；本目录只记录本机复跑，不 push、不 merge `main`
- 宿主：Windows 11 家庭中文版 10.0.26200；Python 3.13.9
- 发布候选：`Temp/T30/functional-candidate-02/lfz.exe`，1,209,344 B，SHA-256
  `E7C2CD40CFB721113CC5E33D4956EF2C46E31BEAB70FBCC2B3C3D2264CEA8194`
- `dist/lfz.exe`：由上述候选**原样复制**（`dist/` 被 `.gitignore` 忽略，不入库），复跑前后 SHA-256 均为
  `E7C2CD40CFB721113CC5E33D4956EF2C46E31BEAB70FBCC2B3C3D2264CEA8194`，字节数与候选一致。

| 命令 | 退出码 | 结果 | 原始输出 |
|---|---:|---|---|
| `dist\lfz.exe test --json` | 0 | `total=229`、`passed=229`、`failed=0`、`errored=0` | `dist-test.json`（23,344 B，SHA-256 `D7C39AE2B3D0E81352F9076DE9FF73DED9E570B2A570DE97B41723AAA015CBA3`） |
| `python -B app\t30_orders\verify.py --binary dist\lfz.exe` | 0 | `{"status": "completed", "total": 15, "passed": 15}` | `dist-orders-verify.log`（453 B，SHA-256 `06563729F662B456CA6ED53AD4B980F8C319D1DFC93D53033C3975AAC22C4B38`） |

说明：

- `dist-test.stderr.txt` 非空（446 B），内容为测试用例自身的预期 stderr 输出（如 `check 失败` 诊断样例），不是失败；判定以 exit 0 与 JSON `failed=0/errored=0` 为准。
- `dist-orders-verify.stderr.txt` 为空（0 B）。
- `verify.py` 默认证据目录仍为 `Temp/T30-orders-candidate-02/`（被忽略）；本次只把本机 stdout 日志收入本目录，未修改脚本、未改候选。
- 本目录只复跑「发布物的可执行性」，不重复 Rust / 扩展 runner / 性能 / R304 / Agent 对照；这些结论引用 `docs/reports/` 中对应报告与独立审计。
