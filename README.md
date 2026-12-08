# LFZ

LFZ 是一门**动态类型、表达式导向**的通用脚本语言。它强调“万物皆值，值皆可流”：`if`、代码块和函数都可以产生值，`|>` 管道则让数据处理步骤按阅读顺序连接起来。解释器由 Rust 实现，无第三方运行时依赖。当前版本为 **2.0.1**。

## 看一眼 LFZ

每个 `.lfz` 文件的第一行必须是 `#42`。将下面的程序保存为 `hello.lfz`：

```lfz
#42
fn sum_even(xs) {
    xs |> filter((x) => x % 2 == 0) |> reduce((acc, x) => acc + x, 0)
}

print(sum_even([1, 2, 3, 4, 5]))
```

运行后输出 `6`。`filter` 筛出偶数，`reduce` 对它们求和；管道中的值会作为函数的最后一个实参传入。

LFZ 还提供：

- 数值、字符串、布尔值、数组，以及可通过 `.字段` 或 `["键"]` 访问的 `struct`；
- 函数、lambda、闭包、`if`、`while`、`for … in` 和模块；
- 字符串插值、`enum`、`switch` 表达式与命名实参；
- JSON、CSV、文件读写等内置能力，以及用于观察变量写入的独占行 `; … ;` 调试范围。

条件必须是布尔值；越界、类型不匹配等问题会报告带源码位置的错误。更完整的语言说明见 [开发者指南](docs/guide/README.md)、[离线交互教程](docs/tutorial/lfz-tutorial.html) 和 [语法与语义规范](docs/spec/)。

## 安装与运行

**Windows**：从 [v2.0.1 Release](https://github.com/NeitherTourRest/lfz-programing-language/releases/tag/v2.0.1) 下载 `lfz.exe`，放进仓库根目录下的 `dist/`（没有此目录可自行创建）。也可以安装 Rust 工具链，在仓库根目录执行 `cargo build --release`；构建结果位于 `target/release/`。`dist/` 和 `target/` 是构建产物目录，不随 Git 仓库提供。

在 PowerShell 中，从仓库根目录运行：

```powershell
.\dist\lfz.exe --version
.\dist\lfz.exe run .\examples\hello.lfz
.\dist\lfz.exe check .\examples\hello.lfz
.\dist\lfz.exe test --json
```

如果采用 `cargo build --release`，将上面的 `.\dist\lfz.exe` 换为 `.\target\release\lfz.exe`。运行临时代码可使用 `lfz -e "print(1 + 2)"`；`-e` 模式不要求 `#42`。其他命令及错误排查见 [开发者指南](docs/guide/README.md)。

## 探索项目

| 内容 | 入口 |
| --- | --- |
| 更多程序示例 | [`examples/`](examples/) |
| 人类向开发指南及离线网页 | [`submission/人类开发指南/`](submission/人类开发指南/) |
| LFZ 语言规范 | [`docs/spec/`](docs/spec/) |
| 编程 Agent 使用的 LFZ 指南 | [`.opencode/skills/lfz-programming/`](.opencode/skills/lfz-programming/) |
| 解释器源码及测试 | [`src/`](src/) · [`tests/`](tests/) |
| LFZ 编写的数据治理应用 | [`SkillTest/`](SkillTest/) |
| 性能测试、报告与演示材料 | [`benchmarks/`](benchmarks/) · [`docs/reports/`](docs/reports/) · [`docs/slides/`](docs/slides/) |
| VS Code 扩展源码 | [`LFZ_VSCode_Plugin/`](LFZ_VSCode_Plugin/) |

`SkillTest/` 中的 AG News 原始数据与生成输出未入库，下载及复现步骤见其 [真实数据报告](SkillTest/REAL_DATA_REPORT.md)；原始数据缺少可验证的 `group_id`，不能据此宣称已证明文档级防泄漏。性能数字与适用场景以对应报告为准，不将 CSV 内置函数的任务级优势概括为通用计算优势。

项目使用 [MIT License](LICENSE)。
