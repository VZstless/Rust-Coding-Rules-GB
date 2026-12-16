# Rust-Coding-Rules-GB

依据 SJ/T《信息技术 程序设计语言 Rust 编码规则》（2025-1115T-SJ 报批稿）整理的
**rustfmt 规则 + Clippy/Rustc 规则 + 自定义 `gb-clippy` 规则 + 可运行测试用例**。

## 目录

| 路径 | 作用 |
| --- | --- |
| `rustfmt.toml` | 规则 7.1 / 7.3 / 7.4 / 10.4：行宽 100、4 空格缩进、禁用 Tab、结构边界换行、运算符前置续行、空行控制、注释换行、文档代码格式化、强制显式 `extern "C"` ABI 等。 |
| `Cargo.toml` 的 `[lints]` | 规则到 Rustc / Clippy lint 的映射（命名、转换、内部可变性常量、数值转换/溢出、下标、递归格式化、智能指针嵌套、must_use、Hash/Eq 一致性、通配符导入、unsafe/FFI/并发/内存等）。生产代码默认 `deny`。 |
| `clippy.toml` | Clippy 数据配置：禁用 `libc::localtime` 等不可重入 C 函数、禁用 `strcat`/`strcpy`/`sprintf`、禁用异步中的 `std::thread::sleep`、禁用无意义占位命名等。 |
| `src/gb_lint.rs` | 内置 Clippy 无法直接新增 lint 时实现的自定义 `gb::规则号` 检查器（`syn` AST + 文本规则）。 |
| `src/bin/gb-clippy.rs` | 自定义检查器命令行，用法：`cargo run --bin gb-clippy -- src`。 |
| `src/rules.rs` | 全部条款到执行方式、测试文件的映射表；`cargo run` 可打印完整清单。 |
| `tests/ch06_*.rs` … `tests/ch15_*.rs` | 标准中每个正例/反例对应的测试用例。 |
| `tests/custom_lints.rs` | 自定义 `gb::*` lint 的正反例测试。 |
| `gb-proc-macros/` | 规则 14.1 正例：真实过程宏卫生性测试。 |
| `gb-macro-crate/` | 规则 14.5/14.6 正例：跨块包导出宏与 `use 块包名::宏名`。 |

## 验证命令

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo run --bin gb-clippy -- src
cargo run                      # 打印全部条款映射
```

## 正例 / 反例测试约定

- **正例**：直接运行标准片段逻辑并 `assert!` 期望结果。
- **反例（可编译）**：运行后通过 `reject("规则号", "原因")` 触发
  `#[should_panic(expected = "不符合国标 规则 X")]`，测试输出直接说明违反的国标条款和原因。
- **反例（原代码故意编译不通过）**：不把不可编译代码留在测试主体中；改为可编译的等价演示
  （如用 `Option::take` 表达所有权转移、`catch_unwind` 捕获溢出/越界 panic、
  `black_box` 阻止常量折叠等），再 `panic!` 输出原因。原始反例源码同时作为 fixture 字符串交给
  `gb-clippy` 验证相应 lint 能识别。
- 测试文件因收录标准示例和故意反例，在文件头显式放行部分 Clippy lint；规则的强制检查配置在
  `Cargo.toml [lints]`、`clippy.toml` 和 `src/gb_lint.rs` 中生效。

## 标准明确允许的例外

- 规则 8.4.2 注：索引已被逻辑证明不会越界时可直接 `[]` 访问。
- 规则 12 注：确认不会失败或逻辑错误无法继续时允许 `unwrap()` / `expect()` 立即 panic。
- 规则 13 注 1：块包提供 prelude 时允许 `prelude::*` 导入。
- 规则 15.2.7：C 缓冲区函数在完成空指针、容量、终止符校验后可以使用（否则使用 Rust 安全替代）。
