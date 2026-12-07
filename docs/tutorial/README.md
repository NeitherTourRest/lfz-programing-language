# LFZ 单页语法教学（docs/tutorial）

本目录放一份**完全自包含、离线可开**的 LFZ 语法教学网页，风格模仿菜鸟教程（runoob.com）：
顶部标题栏 + 左侧粘性目录 + 右侧正文，代码块深色底、带「复制」按钮，每个实例下面直接给出真实的「运行结果」。

- 入口文件：**`lfz-tutorial.html`**（单文件；CSS / JS 全部内联，无 CDN、无构建、无外部图片）
- 实例验证记录：**`evidence.md`**（每个实例的源文件、命令、退出码、stdout/stderr 哈希）

---

## 1. 怎么打开

直接双击 `lfz-tutorial.html`，或在命令行打开：

```console
# Windows（在仓库根目录）
start docs\tutorial\lfz-tutorial.html

# 或者用浏览器打开本地文件
docs\tutorial\lfz-tutorial.html
```

页面不依赖网络。断网、拷到 U 盘、发给别人，都能正常显示。

---

## 2. 页面结构

| 区块 | 内容 |
|---|---|
| 顶栏 | 标题、版本 `V2.0.1`、开发者指南 / 语法规范 / 示例证据链接 |
| 左侧目录 | 12 章按「入门 / 语言基础 / 函数与数据流 / 实战与排错」分组；滚动时高亮当前章节；顶部输入框可按关键字过滤 |
| 正文 | 每章按「概念 → 语法 → 实例 → 常见错误」组织；实例的代码块右上角有「复制」按钮 |
| 运行结果 | 每个实例下方独立结果框：绿色为正常输出（`exit 0`），红色为**预期错误**（`exit 2`，展示真实 stderr） |
| 章末 | 「上一节 / 下一节」链接，可按顺序通读 |
| 页脚 | 版本、生成日期、实例数量、解释器 SHA-256 与证据文件入口 |

12 章目录：

1. LFZ 是什么（一句话 + 四个关键词、`#42`、安装 / `run` / REPL / `check`）
2. 变量与类型（`let` / `var`、五种基础类型、无 truthiness、i64 溢出）
3. 数组与 struct（引用语义、`.字段` 与 `["键"]`、字面量与方法）
4. 运算符与表达式（算术 / 比较 / 逻辑、一切皆表达式、优先级表）
5. 流程控制（`if` / `else`、`while`、`for`、`switch` 表达式）
6. 函数（`fn`、尾表达式返回、lambda、闭包 cell、递归上限）
7. 管道与高阶函数（`|>`、`_`、`map` / `filter` / `reduce` / `sortBy` / `findIndex`）
8. V2 亮点（string-backed `enum`、命名实参、`; … ;` 调试范围）
9. 错误处理（13 个错误类、结构化错误、`attempt`、`assert` vs `check`、执行限额）
10. 数据（JSON、CSV、文件、`argv` / stdin）
11. 内置函数速查表（79 个内置，按类别 + 签名 + 一句话，标注 data-last）
12. 常见陷阱与 FAQ（旧 `;;`、O(n²) 写法、字符串下标、enum 迭代、GUI 说明）

---

## 3. 实例与验证

- 全部实例都来自本页代码块，使用 **`dist\lfz.exe`** 逐一实跑；该文件即当前 V2.0.1 发布物：
  - 1,485,824 bytes
  - SHA-256 `E53AB45077573630E371FBC21CA70CAF47CEB4A5EAD80C9A1091ED2E477349D2`
  - `--version` → `lfz 2.0.1`
- V2.0.1 只修测试 runner，解释器语义与 V2.0.0 相同；42 例的 exit 与 stdout/stderr SHA-256 已在新 dist 上复验，与 V2.0.0 逐项一致（见 `evidence.md` §7）。
- 共 **42** 个实例：
  - **28** 个正常实例，`exit 0`；结果框展示 stdout 文本（展示时统一去掉末尾换行）。
  - **14** 个预期错误实例，`exit 2`；结果框展示真实 stderr（Traceback + 错误类 + 消息，同样去掉末尾换行）。
- 另有 2 个输入文件：`orders.csv` 与 `bad_syntax.lfz`，内容与完整哈希记录在 `evidence.md` §4（均以 LF 结尾）。
- 逐例命令、退出码、stdout 字节数、stdout/stderr 的 SHA-256 见 **`evidence.md`**。
- 这些实例按本页 12 章结构重新编写（部分与 `docs/guide/` 已验收示例同题，但不是逐字搬运），全部重新实跑，不直接沿用旧输出。

复现单个实例：把代码块复制成同名 `.lfz` 文件（第一行保持 `#42`），在文件所在目录运行。输入文件请连同末尾 LF 一起保存（页面「复制」已包含末尾 LF）：

```console
lfz run hello.lfz
```

预期错误的实例会以退出码 `2` 结束。CSV 实例需要同目录下存在页面中展示的 `orders.csv`。

> 生成器脚本只用于本地批量执行与注入真实输出，放在 `Temp/tutorial-gen/`（构建辅助，不属于交付物）。
> 页面本身不需要任何构建步骤。

---

## 4. 维护规则

1. **语法唯一事实源是 `docs/spec/`**（`syntax.md` / `semantics.md` / `interface-contract.md`，V2 增量见 `V2-contract.md`）。
   本页只做讲解与示例，不定义新语法；与 spec 冲突时以 spec 为准。
2. **不要手改「运行结果」框里的文本**。改了代码就必须重新实跑并同步输出；输出框与证据表必须来自同一批运行。
3. 新增实例时同步更新 `evidence.md`（源文件、命令、exit、输出哈希）与页脚的实例计数。
4. 代码块必须含 `#42` 首行（`lfz -e` / REPL / stdin 片段除外，页面中会明确标注）。
5. 不写性能数字、不宣称「全面提速」；性能口径以仓库根 `README.md` 与 `docs/reports/` 为准。

---

## 5. 与其它教程的关系

- `docs/guide/README.md`：开发者指南（安装、概念、各功能页入口）。
- `docs/guide/tutorial.md`：分步教程（Step 1–N，偏「跟着做」）。
- `docs/guide/lfz-tutorial.html`：V2 初版的单页语法教程（较轻量）。
- 本页 `docs/tutorial/lfz-tutorial.html`：覆盖 12 章、42 个可运行实例的**完整单页教学**，适合第一次接触 LFZ 的读者从头读到尾，也适合当语法速查。

---

生成日期：2026-12-07。所有示例在 `dist\lfz.exe`（V2.0.1，SHA E53AB450…49D2）上实测。
