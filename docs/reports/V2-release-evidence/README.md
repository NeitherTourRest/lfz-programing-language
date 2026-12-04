# V2.0.0 发布物本机复跑证据

> 生成者：release-manager ｜ 日期：2026-12-04 ｜ 分支 `v2-language-identity`
> 发布物：`dist/lfz.exe`，由 `Temp/V2/candidate-02/lfz.exe` 同字节复制（`dist/` 被 `.gitignore` 忽略，不入库）。
> 本目录替代 T30 证据目录，不覆盖 `docs/reports/T30-release-evidence/`。

## 0. 发布物标识

```text
源候选      Temp/V2/candidate-02/lfz.exe
dist 路径   dist/lfz.exe
字节        1,488,384 B
SHA-256     7088DB021FD0AB048C013702F5D50788787DDFE27E939BB35BBFC5F3225FBD39
--version   lfz 2.0.0  (stdout, exit 0)
```

旧 v1.4.0 发布物已归档到 `Temp/V2/archive/lfz-v1.4.0.exe`（复制前核验）：
**1,209,344 B / SHA-256 `E7C2CD40CFB721113CC5E33D4956EF2C46E31BEAB70FBCC2B3C3D2264CEA8194`**，与替换前 `dist/lfz.exe` 字节一致。

## 1. 复跑命令与结果（Windows 11 10.0.26200、Python 3.13.9）

### 1.1 版本

```text
dist\lfz.exe --version
  -> stdout: lfz 2.0.0
  -> exit 0
```

### 1.2 黑盒测试

```text
dist\lfz.exe test --json > dist-test.json 2> dist-test.stderr.txt
  -> exit 0
  -> ok=true total=248 passed=248 failed=0 errored=0 （cases 数组长度 248）
  -> dist-test.json        50,542 B  SHA-256 0B3F1348CFCD64A9785C795BEBABA61EB149B9980AE91E6F846098811DC6F227
  -> dist-test.stderr.txt  682 B（测试自身预期 stderr，含 check 失败样例，非失败）
```

### 1.3 sortviz 应用

```text
python -B app\verify_sortviz.py --lfz dist\lfz.exe --expected-sha 7088db02…fbd39 ^
    --output docs/reports/V2-release-evidence/dist-sortviz.json
  -> exit 0
  -> {"passed": 16}
  -> default golden 4,152 B / SHA 098c6f89…1a79
  -> custom  golden 1,654 B / SHA 88b11430…5531
  -> 150 次排序自测失败 0
  -> V1 历史 golden 由归档 v1.4.0（e7c2cd40…）复现 SHA 12e40cbd…1358（仅历史留档）
  -> 候选 SHA before == after == 7088db02…fbd39
```

（`--output` 必须指向一个**尚不存在**的新路径，故显式写入本目录；默认输出路径已存在时脚本会拒绝覆盖。）

### 1.4 t30_orders 应用

```text
python -B app\t30_orders\verify.py --binary dist\lfz.exe --expected-sha 7088db02…fbd39 ^
    --work Temp/V2-release/orders-verify
  -> exit 0
  -> {"status":"completed","total":15,"passed":15}
```

**注意（已知口径）**：`app/t30_orders/verify.py` 的默认 `EXPECTED_SHA` 仍绑定 T30 的 v1.4.0（`e7c2cd40…`），因此 brief 中的裸命令
`python -B app\t30_orders\verify.py --binary dist\lfz.exe` 会被 SHA 守卫拒绝、exit 2（原始输出见 `dist-orders-verify-default-fail.log`）。
这与 verifier 在候选 02 上显式传 `--expected-sha` 的做法一致；T30 应用默认绑定 T30 候选属预期，不是 V2 缺陷。

## 2. 本目录文件

| 文件 | 说明 |
|---|---|
| `README.md` | 本说明 |
| `dist-test.json` | `lfz test --json` 原始输出（248/248） |
| `dist-test.stderr.txt` | 测试自身 stderr（682 B，预期） |
| `dist-sortviz.json` | sortviz 16 项检查明细与 golden SHA |
| `dist-sortviz.log` | sortviz 复跑一行摘要 |
| `dist-orders-verify.log` | t30_orders 15/15（显式候选 02 SHA） |
| `dist-orders-verify-default-fail.log` | 裸命令因默认 v1.4.0 SHA 守卫失败的原样记录（口径说明） |

## 3. 边界

- 以上仅为**发布物可执行性/复现性**证据，不重复 verifier 的功能验收结论。
- 性能 R304 仍 **OPEN**（两窗 16/19），本节不含性能结论；详见 `docs/reports/V2-performance-final.md` 与 `V2-final-verification.md`。
- `dist/` 与 `Temp/` 不入库；交付包须附带本机 `dist/lfz.exe`（SHA 同上）或由候选 02 原样复制。

## 4. 发布回执（tag / 归档）

- annotated tag **`v2.0.0`** 对象 SHA `2a74af32bd9a32b76ed2a4156ea61ab85943c9de`，peel commit `e9b45197fee67cda40c49f136fe5592112d2a8a4`；tag 未移动/未重打。
- `v1.4.0` 未动：对象 `8e100317fb6a063c88f6b6d35b8849f588c15705`，指向 `448e6ba`。
- 归档 `Temp/V2/archive/lfz-v1.4.0.exe`：1,209,344 B，SHA-256 `E7C2CD40CFB721113CC5E33D4956EF2C46E31BEAB70FBCC2B3C3D2264CEA8194`。
- 本目录回执由 tag 之后的 post-tag 提交 `chore(release): record v2.0.0 receipt` 补记；未 push、未 merge `main`。
