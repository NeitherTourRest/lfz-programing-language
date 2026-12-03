# T30-05B-register：CSV 模块接入统一构建

前置：reader必须独立复审双GO，team-lead实际派工后才实施。tooling-dev唯一只改 `src/lib.rs` 加契约指定的 `pub(crate) mod csv;`（顺序沿项目习惯），不改reader、旧测试、其它源码或规范。新报告 `docs/reports/T30-csv-registration.md` 与本人STATUS/JOURNAL；所有工件当前项目内，不提交/委派。

1. 用现有T30环境，先 `cargo test --offline --release --lib -- --list` 保存注册前CSV测试缺席证据（不是运行断言RED）。
2. 注册模块，确认统一Cargo实际列出18条 `csv::tests::`（F03修订后数量），不能仅看编译成功或测试总数猜测。
3. 统一 `cargo test --offline --release -- --test-threads=1`，预期现732+CSV18=750或真实实现后的准确新增总数，完整目标0失败；再实际运行默认并行 `cargo test --offline --release`，核test-only allocator与现有全库测试是否有干扰。若失败，保留并转runtime，不能改掉断言或串行通过冒称并行通过。
4. `cargo build --offline --release` 后用该实际release候选执行 `test --json`，应保持既有182黑盒通过（尚无新语法/内置，因此不据此认证新功能）；保存路径、SHA、源码状态、命令、输出、exit。不要覆盖dist或已有冻结历史候选。
5. `git diff --check -- src/lib.rs`；报告只注册行变动、测试列名与两次全套/黑盒分开统计、未覆盖问题。没有实现新行为，不假造缺失接口RED；此处是配置注册验证。

真实工具链/项目内Rustup junction/TEMP见T30-environment与runtime-foundation环境块；外部工具链只读，禁止下载/安装/全局环境更改。
