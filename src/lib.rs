//! SJ/T《信息技术 程序设计语言 Rust 编码规则》规则映射与自定义 lint 实现。
//! 版权：测试用例；功能：提供规则清单和 gb-clippy
//! 自定义检查；作者：Rust-Coding-Rules-GB；日期：2026-01-01
//!
//! - 格式规则见仓库根目录 `rustfmt.toml`；
//! - 内置 Clippy / Rustc 规则见 `Cargo.toml` 的 `[lints]` 与 `clippy.toml`；
//! - 内置 lint 未覆盖的规则由 [`gb_lint`] 实现（`gb::规则号`）。

pub mod gb_lint;
pub mod rules;

/// 判断一份 Rust 源码是否违反自定义国标 lint，若有则返回全部违规项。
#[must_use]
pub fn check_source(source: &str) -> Vec<gb_lint::Violation> {
    gb_lint::lint_source(source)
}
