# LFZ 项目结构与架构

LFZ 是用 Rust 实现的脚本语言。运行一个 `.lfz` 文件时，解释器先把源码解析成抽象语法树（AST），再沿树执行语句、计算表达式。想知道一句 LFZ 代码怎么运行，可以从命令行入口一路跟到求值器。

## 仓库里有什么

| 位置 | 看什么 |
| --- | --- |
| [src/](../../src/) | Rust 解释器。可执行程序从 `main.rs` 启动，`lib.rs` 列出语言实现的各个模块。 |
| [examples/](../../examples/) · [app/](../../app/) | 前者是短小的 LFZ 示例，后者是完整应用，如排序演示、JSON 路由和多模块批处理。 |
| [tests/](../../tests/) · [benchmarks/](../../benchmarks/) | 前者验证语言和命令行行为，后者用 LFZ 与 Python 的对应程序比较性能。 |
| [docs/](../) | `spec/` 定义语法和语义，`guide/` 面向使用者，`reports/` 记录设计和验收。 |
| [scripts/](../../scripts/) · [dist/](../../dist/) | 构建、安装等脚本在前者，可直接运行的解释器在后者。 |

## 一份脚本怎样运行

1. **读入源码。** `main.rs` 把参数交给 `cli.rs`。执行 `run` 时，`loader.rs` 校验编码、处理换行和文件首行的 `#42`，并保留原始行号的起点。[命令分派](../../src/cli.rs) · [加载器](../../src/loader.rs)
2. **构造语法树。** `lexer.rs` 把字符拆成带位置的记号，`parser.rs` 按语法和运算符优先级把记号组织成 `ast.rs` 定义的节点。例如函数调用节点记录调用目标和参数。[词法分析](../../src/lexer.rs) · [语法分析](../../src/parser.rs) · [节点定义](../../src/ast.rs)
3. **决定执行顺序。** 单文件脚本可以直接求值。有导入或导出声明时，`modules.rs` 收集依赖、检查循环并排出初始化顺序，求值器先执行依赖模块。命令 `check` 复用上述解析和模块检查，到这里就返回。[模块图](../../src/modules.rs) · [求值器](../../src/evaluator.rs)

## 求值时谁负责什么

`evaluator.rs` 每遇到变量名，就按作用域查找绑定；遇到函数调用，就计算实参并分派调用。`env.rs` 管理变量与闭包共享的槽位，`value.rs` 表示槽位里存放的数、数组、结构体和函数等值。[作用域](../../src/env.rs) · [运行时值](../../src/value.rs)

`builtins.rs` 实现内置函数。像 `findIndex` 这样接受 LFZ 函数的内置，会把回调交还求值器执行。需要访问宿主时，求值器把逐行读取、受控子进程和 HTTP 请求分别交给 `line_reader.rs`、`process_control.rs` 和 `http_control.rs`；报错时通过 `span.rs` 的行列与 `source.rs` 的来源信息定位到源码。[内置函数](../../src/builtins.rs) · [来源信息](../../src/source.rs)

## 其余模块一览（当前 26 个 `.rs` 文件）

上两节讲了主链路，下表补全 `src/` 下每个文件的职责（2026-12-06 实测为 26 个 `.rs` 文件）：

| 文件 | 职责 |
| --- | --- |
| `main.rs` | 进程入口，把命令行交给 `cli.rs`。 |
| `lib.rs` | 库入口，声明并串联各个实现模块。 |
| `cli.rs` | 解析参数与执行选项，分派 `run` / `check` / `test` / `fmt` / `repl` 等子命令。 |
| `loader.rs` | 读入源码文件，校验编码与换行，检查首行 `#42`。 |
| `source.rs` | 维护来源文件表，让错误与 traceback 指向真实文件。 |
| `span.rs` | 表示源码行列区间，负责错误位置的渲染。 |
| `lexer.rs` | 把字符流切成带位置的记号。 |
| `ast.rs` | 定义语法树节点。 |
| `parser.rs` | 按语法与优先级构造 AST，并实现管道 `|>` 的改写。 |
| `modules.rs` | 收集 import/export 依赖、检查循环并排出模块初始化顺序。 |
| `evaluator.rs` | 执行语句、计算表达式、调用函数。 |
| `env.rs` | 管理作用域、变量槽位与闭包捕获。 |
| `value.rs` | 表示运行时值：数、字符串、数组、结构体、函数等。 |
| `builtins.rs` | 实现全部内置函数，含高阶函数的回调调度。 |
| `csv.rs` | 实现 CSV 内置（`csvRead` / `csvGroupSum`，T30 记录解构 / CSV 能力）。 |
| `error.rs` | 定义错误类、中文消息与错误载荷。 |
| `json.rs` | 运行时私有 JSON 小工具：解析 `cases.json` 清单、编码 `--json` 状态输出。 |
| `json_codec.rs` | 实现 LFZ 值 ↔ JSON 的严格编解码（整数精确、拒绝重复键、深度有界，规范 §16）。 |
| `formatter.rs` | 实现 `lfz fmt` 的保真空白格式化（规范 §27）。 |
| `line_reader.rs` | 实现 `forEachLine` 的有界逐行读取。 |
| `process_control.rs` | 实现 `exec` 的受控子进程与输出限额。 |
| `process_control/fixture.rs` | `exec` 测试用的子进程夹具程序。 |
| `process_control/windows.rs` | `exec` 的 Windows 后端（Job 对象、句柄与超时）。 |
| `http_control.rs` | 实现 `httpRequest` 的受控 HTTP 请求与响应限额。 |
| `http_control/windows.rs` | `httpRequest` 的 Windows WinHTTP 后端。 |
| `test_runner.rs` | 实现 `lfz test` 的用例发现、执行与汇总。 |

## 跟读一个例子

在 `jsonroute.lfz` 的 `route` 中，先校验所有规则，再执行 `rules |> findIndex(回调)`。解析器的 `desugar_pipe` 把它改写成普通调用 `findIndex(回调, rules)`。内置实现 `h_find_index` 按顺序调用回调，首次命中就返回下标。若三条规则中第二条首次命中，结果是 `index = 1`、`checked = 2`，第三条已经过校验，但无需再匹配。[应用源码](../../app/jsonroute.lfz) · [管道解析](../../src/parser.rs) · [查找实现](../../src/builtins.rs)
