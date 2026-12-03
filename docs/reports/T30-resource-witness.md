# T30 R-144 独立资源见证脚本（verify_resources.py）

> 交付者：verifier（只验证、不修复）。日期：2026-12-03。
> 对应需求：R-144（资源边界：cancel/deadline、CSV native 不扣 LFZ steps、全局终止不能被 attempt 吞、成功/失败/取消路径在本函数返回前释放文件句柄；证据为本脚本）。
> 脚本路径：`docs/reports/T30-independent-evidence/verify_resources.py`
> 接口（R-144 规定）：
> ```
> python -B docs/reports/T30-independent-evidence/verify_resources.py --binary Temp/T30/functional-candidate-02/lfz.exe
> ```
> 成功 exit 0；失败/缺件/无法验证 exit 非零。本脚本**不调用任何作者 harness**，只直接调用 cargo 并解析原始输出。

---

## 1. 实跑结果（候选02）

命令（在上面接口基础上实测；退出码由脚本自身给出）：

```
python -B docs/reports/T30-independent-evidence/verify_resources.py \
  --binary Temp/T30/functional-candidate-02/lfz.exe
# exit 0，末行 RESULT: PASS
```

最终 PASS 运行目录（非覆盖旧证据，按时间戳新建）：
`Temp/T30-resource-witness/run-20261203-231214/`
- `verify.log`（全部命令 + 原始 stdout/stderr + exit）
- `results.json`（结构化结论）
- `mutation/`（Temp 变异源码副本；**未碰真实 src**）
- `mutation-target/`（变异体独立 target）

`results.json` 关键字段（实测）：

| 检查 | 结果 |
|---|---|
| 候选路径/字节/SHA | `E7C2CD40CFB721113CC5E33D4956EF2C46E31BEAB70FBCC2B3C3D2264CEA8194`，1,209,344B，`binary_sha_match=true` `binary_bytes_match=true` |
| source-manifest 一致性 | 检查 28 个源文件，`mismatches=0`，`match=true`（当前源码与候选02 source-manifest **逐字节一致**） |
| 定向资源测试 | `running=14 passed=14 failed=0 filtered=593 result_ok=true` |
| 变异判别力 | `mutation.status=demonstrated`：变异体构造测试 `failed=1`；变异体前段负控 `passed=1 failed=0` |
| 总判决 | `verdict=PASS exit=0` |

从真实 cargo 输出解析到的确定性正/负控（脚本断言其存在且数值有效）：

```
[05D-construct] prefix=30000 copies=30032 total=40000 construction_copies=32
[05D-last-agg]  prefix=30000 copies=30000 construction_copies=0
[05D-deadline]  prefix=30000 copies=30032 construction_copies=32
[05D-priority]  prefix=30000 copies=30032 reason=Cancelled
[05D-live]      prefix=30000 mid_call_exclusive_open_ok=Some(false)
[05D-read]      key_len=257 copies=1
```

脚本对这些断言：`construction_copies>0 且 copies<total 且 copies>prefix`；`last-agg construction_copies==0`；`deadline construction_copies>0`；`priority reason==Cancelled`；Windows `mid_call_exclusive_open_ok==Some(false)`；`read copies>=1`。任一缺失/不符即 exit 非零。

---

## 2. 脚本验的是哪 4 层（不是空 PASS）

1. **候选身份**：路径存在、字节数、SHA-256（默认候选02；可 `--expected-sha/--expected-bytes` 覆盖）。不符 → exit 2。
2. **源码↔候选一致**：读取候选旁 `source-manifest.json` 的 `sources[]`，逐项比对当前项目源文件的 `bytes`+`sha256`（本次 28/28 全等）。任何漂移说明“跑的不是候选源” → exit 2；无误则证明编译的测试确实来自生成候选的同一份源码。
3. **真实编译+运行资源测试**：用项目内 Rust 1.90.0（`Temp/toolchain/.../bin`，`CARGO_HOME/RUSTUP_HOME/CARGO_TARGET_DIR/TEMP/TMP/RUSTC/PATH` 全指向项目内 `Temp`）执行
   `cargo test --offline --release --lib t30_csv_builtin_tests -- --test-threads=1 --nocapture`，
   解析原始结果。**0 用例 / 编译失败 / 断言失败 / 缺必需测试** 任一 → exit 非零；并额外断言 6 条资源测试存在且 ok（含 Windows 专用 `cfg(windows)` 释放测试，非 Windows 主机不强制该项）。
4. **判别力（变异，默认执行）**：在 `Temp/T30-resource-witness/run-*/mutation/` 复制 `Cargo.toml/Cargo.lock/src`，**仅改副本** `value.rs::try_from_fields_with_poll` 为“无任何内部 poll”的等价建索引实现，独立 target 构建；断言构造内 cancel 测试 **FAILED**（本次 `passed=0 failed=1`，panic 含 “construction key copies exceed one internal poll window”），并断言同一变异体上“前段负控”仍 **通过**（`passed=1 failed=0`），以证明判别力**针对最终对象构造内部 poll**，而非泛泛失败。若变异体构造测试竟然通过 → 判定“测试无判别力” → exit 非零。`--skip-mutation` 可跳过并如实记 `skipped`（不冒称已做变异）。

---

## 3. 反向控制（证明不会“伪造 PASS”）

| 场景 | 实测 | exit |
|---|---|---|
| 正常候选02 | PASS，14/14，变异 demonstrated | **0** |
| 故意给错 `--expected-sha`（全 0） | `VERDICT: FAIL - candidate binary bytes/sha mismatch` | **2** |
| 不存在的 `--binary` | `VERDICT: CANNOT_VERIFY - binary not found` | **3** |

另：脚本在 `--nocapture` 下测试自身的 stdout 会插入到 `test name ...` 行，解析器按“行首 `test <name>` + 汇总行 `passed/failed` 为准 + 短名归一”处理，避免因输出交错误判；早期两次 FAIL 运行（`run-20261203-230937`、`run-20261203-231052`）是本脚本解析器自身的调试失败，已保留在 `run-index.jsonl`，不代表产品失败；最终 `run-20261203-231214` 为 PASS。

---

## 4. 未覆盖 / 残余限制（如实）

1. **候选二进制未重建**：脚本校验候选 SHA/字节与源码 manifest，并编译当前（与候选 manifest 逐字节相同）的源码跑测试；它**不重新构建候选 exe**。正式发布仍应由 tooling 重建候选并复验。
2. **突变只证明“内部 poll 缺失会被抓”**：变异体只删除 `try_from_fields_with_poll` 的内部 poll；`csvRead` 单行构造内部注入本脚本未单独做（由 `csvGroupSum` 组结果对象代表），与 05D 报告一致。
3. **平台**：Windows 专用 `share_mode(0)` 释放测试在 Windows 主机执行并通过；非 Windows 主机上该测试被 `cfg` 排除，脚本不强制（也不声称已验非 Windows 释放）。
4. **单次 std 硬实时**不承诺（trim/parse/hash/分配为同步 std 单次边界），脚本不测实时。
5. 脚本运行需项目内可用的 Rust 工具链；缺工具链时按“无法验证” exit 3，不伪造。
6. 性能/Agent/对照不在本脚本范围。

---

## 5. 结论

R-144 所欠的“运行同候选资源验证接口”已交付并**在候选02 上实跑 exit 0**：
- 候选身份 + 28/28 源码 manifest 一致；
- 14/14 资源/功能测试通过，含 6 条运行中终止/构造内终止/前段负控/deadline/优先级/Windows 释放；
- 变异判别力 demonstrated（删内部 poll → 构造测试失败、前段负控仍过）；
- 反向控制确认错误候选/缺件会 exit 非零，非空 PASS。

该接口可并入 R-144 验收；仍受 §4 限制（未重建候选、非 Windows 未验）。
