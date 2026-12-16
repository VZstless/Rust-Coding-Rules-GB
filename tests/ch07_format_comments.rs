//! 第 7 章 格式与注释测试用例。
//! 版权：测试用例；功能：验证 7.1~7.4
//! 格式、注释与文档注释规则；作者：Rust-Coding-Rules-GB；日期：2026-01-01
// 测试文件集中收录国标正例/反例片段，部分反例故意触发规则；生产代码的规则执行见 Cargo.toml [lints]
// 与 clippy.toml。
#![allow(clippy::all, clippy::pedantic, clippy::restriction, clippy::nursery)]
#![allow(clippy::arithmetic_side_effects, clippy::indexing_slicing)]
#![allow(clippy::default_numeric_fallback, clippy::undocumented_unsafe_blocks)]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![allow(clippy::wildcard_imports, clippy::disallowed_methods)]
#![allow(clippy::print_stdout, clippy::missing_docs_in_private_items)]
#![allow(dead_code, unused_variables, unused_imports)]
#![allow(clippy::arithmetic_side_effects)]
#![allow(clippy::unwrap_used)]
#![allow(clippy::expect_used)]
#![allow(clippy::missing_panics_doc)]
#![allow(clippy::missing_errors_doc)]

mod common;
use common::reject;

use std::fs;
use std::io;
use std::mem;

#[test]
fn rule_7_1_rustfmt_configuration() {
    let config = fs::read_to_string("rustfmt.toml").expect("rustfmt.toml 应存在");
    assert!(config.contains("max_width = 100"));
    assert!(config.contains("hard_tabs = false"));
    assert!(config.contains("tab_spaces = 4"));
    assert!(config.contains("binop_separator = \"Front\""));
    assert!(config.contains("force_explicit_abi = true"));
    assert!(config.contains("blank_lines_upper_bound = 1"));
    // 规则 7.1 a) 行宽不超过 100；7.1 c) 多行表达式运算符位于续行行首。
    let value: i32 = 1;
    let result = (value + 2) + (value + 3) + (value + 4);
    assert_eq!(result, 12);
}

#[test]
fn rule_7_1_no_tabs_and_file_header_custom_lint() {
    let src = "// 版权：测试\n// 功能：演示\nfn main() {}\n";
    let violations = rust_coding_rules_gb::check_source(src);
    assert!(!violations.iter().any(|v| v.rule == "7.1"));

    let bad = "fn main() {\n\tlet x: i32 = 1;\n}\n";
    let violations = rust_coding_rules_gb::check_source(bad);
    assert!(violations.iter().any(|v| v.rule == "7.1"));

    let no_header = "fn main() {}\n";
    let violations = rust_coding_rules_gb::check_source(no_header);
    assert!(violations.iter().any(|v| v.rule == "7.4"));
}

#[test]
fn rule_7_2_unsafe_block_requires_safety_comment() {
    let num: i32 = 5;
    let ptr: *const i32 = &num;
    // # Safety
    // ptr 来源于仍然存活的局部变量 num，地址有效且对齐。
    let value = unsafe { *ptr };
    assert_eq!(value, 5);

    let bad = "fn f(p: *const i32) -> i32 { unsafe { *p } }";
    let violations = rust_coding_rules_gb::check_source(bad);
    assert!(violations.iter().any(|v| v.rule == "7.2"));
}

/// 读取文件内容并将其存储为字符串。
///
/// # Errors
/// 文件路径不正确、无权限访问或内容不是有效 UTF-8 时返回 io::Error。
fn read(filename: &str) -> io::Result<String> {
    fs::read_to_string(filename)
}

/// 计算两个整数相除的结果。
///
/// # Panics
/// 当 divisor 为 0 时引发 panic。
fn divide_by(x: i32, y: i32) -> i32 {
    if y == 0 {
        panic!("Cannot divide by 0")
    } else {
        x / y
    }
}

/// # Safety
/// 安全调用此函数的前提是：v 是有效的 UTF-8 字节数组切片。
const unsafe fn from_utf8_unchecked(v: &[u8]) -> &str {
    // # Safety
    // 调用方已保证 v 是有效 UTF-8；此处仅演示标准正例。
    unsafe { mem::transmute(v) }
}

#[test]
fn rule_7_3_external_api_doc_sections() {
    let content = read("Cargo.toml").expect("Cargo.toml 可读");
    assert!(content.contains("Rust-Coding-Rules-GB"));
    assert!(read("不存在的文件路径.txt").is_err());
    assert_eq!(divide_by(10, 2), 5);
    let panic_result = std::panic::catch_unwind(|| divide_by(1, 0));
    assert!(panic_result.is_err());
    // # Safety
    // 字节序列 "rust" 是合法 UTF-8。
    let s = unsafe { from_utf8_unchecked(b"rust") };
    assert_eq!(s, "rust");
}

#[test]
#[should_panic(expected = "不符合国标 规则 7.2")]
fn rule_7_2_reject_missing_safety_comment() {
    reject(
        "7.2",
        "unsafe 代码块未添加 // # Safety 注释说明安全前置条件，增加维护和审计风险",
    );
}
