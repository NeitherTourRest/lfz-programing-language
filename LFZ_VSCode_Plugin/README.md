# LFZ Language for VS Code

LFZ 解释型脚本语言的 VS Code 扩展：语法高亮、运行当前文件、语法检查（问题面板定位）和 REPL。

## 功能

- **语法高亮**：`#42` 前导、行/块注释、字符串与 `${...}` 插值、数字（含十六/二/八进制与下划线）、关键字、内置函数、管道 `|>`、函数/结构体/枚举声明、属性访问、调试范围 `; … ;`。
- **运行当前文件**：在集成终端执行 `lfz run <file>`；工作目录为文件所在目录，支持 `argv()` 和终端输入。
- **语法检查**：调用 `lfz check --json`，把错误类、消息和行列位置显示在 VS Code 的“问题”面板。
- **保存时检查**：可选开启 `lfz.checkOnSave`。
- **REPL**：在终端启动 `lfz repl`。
- **代码片段**：`#42`、`fn`、`if`、`for`、`struct`、`enum`、`switch`、调试范围等。

## 环境要求

- VS Code 1.80 或更高版本。
- LFZ 2.0.1 或兼容版本。
- `lfz` 在 `PATH` 中，或在设置中填写解释器绝对路径。

## 安装

在扩展目录中生成 `.vsix` 后安装：

```powershell
code --install-extension .\lfz-language-0.1.0.vsix
```

也可以在 VS Code 的“扩展”视图中选择“从 VSIX 安装…”。

## 使用

打开任意 `.lfz` 文件：

```lfz
#42
let xs = [1, 2, 3]
let doubled = xs |> map((x) => x * 2)
print(doubled)
```

- 点击编辑器标题栏的播放按钮，或按 `Ctrl+Alt+R` 运行。
- 命令面板：`LFZ: 运行当前文件`、`LFZ: 检查语法`、`LFZ: 打开 REPL`。
- 资源管理器中右键 `.lfz` 文件也可以运行或检查。
- 检查失败时，错误会出现在“问题”面板，并带有 `SyntaxError` 等错误类。

## 配置

| 设置 | 默认值 | 说明 |
|---|---|---|
| `lfz.executable` | `lfz` | 解释器路径；可填绝对路径 |
| `lfz.extraArgs` | `[]` | 运行前的额外 CLI 选项，例如 `--allow-http` |
| `lfz.scriptArgs` | `[]` | `--` 之后传给 `argv()` 的脚本参数 |
| `lfz.saveBeforeRun` | `true` | 运行前保存 |
| `lfz.saveBeforeCheck` | `true` | 检查前保存 |
| `lfz.checkOnSave` | `false` | 保存 `.lfz` 时自动检查 |

示例：让脚本读取命令行参数：

```json
{
  "lfz.scriptArgs": ["input.jsonl", "config.json", "output"]
}
```

等价于：

```powershell
lfz run .\script.lfz -- input.jsonl config.json output
```

## 设计边界

- 高亮使用 TextMate 语法，是**词法级**高亮；不会解析类型、名称或跨文件语义。
- “检查语法”调用 `lfz check`，只验证加载/解析阶段，不检查名称、类型或文件 IO，也不执行程序。
- 运行在 VS Code 集成终端中进行，因此 `input()` 等标准输入仍然可用；工作目录是当前 `.lfz` 文件所在目录。
- 扩展不捆绑 LFZ 解释器，需要单独安装或构建。

## 开发

不需要编译步骤，`extension.js` 直接运行：

```powershell
npm install
npm test
code --extensionDevelopmentPath="$PWD"
```

`npm test` 会校验扩展清单、语法文件和命令注册，并用 `vscode-textmate` 对 `test/syntax-sample.lfz` 做 22 项 token scope 检查。修改 `syntaxes/lfz.tmLanguage.json` 后，重新加载 VS Code 窗口即可看到高亮变化。

## 目录

```text
package.json                 扩展清单与贡献点
extension.js                 运行、检查、REPL 命令
language-configuration.json  括号、注释、缩进与自动闭合
syntaxes/lfz.tmLanguage.json TextMate 语法
snippets/lfz.json            LFZ 代码片段
test/syntax-sample.lfz       高亮与检查用样例
```
