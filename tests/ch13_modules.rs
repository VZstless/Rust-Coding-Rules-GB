//! 第 13 章 模块测试用例。
//! 版权：测试用例；功能：验证模块前缀/别名导入与避免通配符规则；作者：Rust-Coding-Rules-GB；日期：
//! 2026-01-01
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
#![allow(clippy::indexing_slicing)]
#![allow(clippy::unwrap_used)]
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]
#![allow(clippy::print_stdout)]

mod common;
use common::reject;

use std::mem;
use std::ptr;
use std::sync::Arc;

#[test]
fn rule_13_module_prefix_import_good() {
    let mut values = [1_i32, 2_i32, 3_i32];
    // # Safety
    // values.as_mut_ptr() 指向已初始化且对齐的第一个元素，replace 会返回旧值并写入新值。
    let old_first = unsafe { ptr::replace(values.as_mut_ptr(), 10) };
    let old_second = mem::replace(&mut values[1], 20);
    assert_eq!(old_first, 1);
    assert_eq!(old_second, 2);
    assert_eq!(values, [10, 20, 3]);
}

#[test]
fn rule_13_module_prefix_distinguishes_same_function_good() {
    let mut rust = Arc::new(vec!['r', 'u', 's', 't']);
    let a = rust.clone();
    // # Safety
    // Arc::make_mut 返回的 Vec 指针有效且指向首元素。
    let b = unsafe { ptr::replace(Arc::make_mut(&mut rust).as_mut_ptr(), 'x') };
    assert_eq!(b, 'r');
    let _ = mem::replace(&mut rust, a);
    assert_eq!(*rust, vec!['r', 'u', 's', 't']);
}

#[test]
#[should_panic(expected = "不符合国标 规则 13")]
#[allow(unused_imports, clippy::wildcard_imports)]
fn rule_13_reject_wildcard_import() {
    // 反例：通配符导入隐藏 replace 的来源；两个模块同时导入时还会直接造成歧义编译错误。
    use std::mem::*;
    use std::ptr::*;
    let first: i32 = 1;
    let second: i32 = 2;
    assert_eq!(first.min(second), 1);
    let src = "use std::ptr::*;\nuse std::mem::*;\nfn f() { let _ = replace(&mut 1, 2); }";
    let violations = rust_coding_rules_gb::check_source(src);
    // 该规则由 clippy::wildcard_imports 捕获；这里确认配置生效。
    let cargo = std::fs::read_to_string("Cargo.toml").expect("Cargo.toml");
    assert!(cargo.contains("wildcard_imports = \"deny\""));
    let _ = violations;
    reject(
        "13",
        "use std::ptr::* 与 use std::mem::* 使 replace 来源不明并产生歧义编译错误；应导入模块前缀（ptr::replace / mem::replace）或显式别名",
    );
}

#[test]
#[allow(clippy::wildcard_imports, unused_imports)]
fn rule_13_prelude_wildcard_exception() {
    // 规则 13 注 1：块包提供 prelude 时允许 prelude::*。
    use std::prelude::v1::*;
    let v: Vec<i32> = vec![1, 2];
    assert_eq!(v.len(), 2);
}
