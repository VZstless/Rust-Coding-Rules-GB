//! 第 12 章 出错处理测试用例。
//! 版权：测试用例；功能：验证 Option/Result 显式处理与 unwrap
//! 使用边界；作者：Rust-Coding-Rules-GB；日期：2026-01-01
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
#![allow(clippy::panic)]

mod common;
use common::reject;

use std::fs;
use std::io::Write;

fn read_config(path: &str) -> Result<String, std::io::Error> {
    match fs::read_to_string(path) {
        Ok(content) => Ok(content),
        Err(e) => {
            use std::io::ErrorKind;
            match e.kind() {
                ErrorKind::NotFound => eprintln!("配置文件未找到"),
                ErrorKind::PermissionDenied => eprintln!("配置文件权限不足"),
                _ => eprintln!("读取配置文件发生其他错误"),
            }
            Err(e)
        },
    }
}

#[test]
fn rule_12_match_explicit_handling_good() {
    let path = std::env::temp_dir().join("gb_rule_12_config.txt");
    fs::write(&path, "mode=release").expect("写临时文件");
    let content = read_config(path.to_str().expect("utf8 path")).expect("读取成功");
    assert_eq!(content, "mode=release");
    let _ = fs::remove_file(&path);
    assert!(read_config("/definitely/not/exist_gb_config.txt").is_err());
}

#[test]
fn rule_12_unwrap_when_confirmed_safe_good() {
    // 规则 12 注：确认不会失败时可以使用 unwrap 直接获取结果。
    let number_str = "42";
    let number = number_str.parse::<i32>().unwrap();
    assert_eq!(number, 42);
}

#[test]
#[should_panic(expected = "不符合国标 规则 12")]
fn rule_12_reject_unwrap_on_fallible_io() {
    // 反例：对可能失败的文件操作直接 unwrap，错误时 panic 退出。
    let result = std::panic::catch_unwind(|| {
        let mut file = std::fs::File::create("/definitely/not/exist_dir_gb/config.txt").unwrap();
        file.write_all(b"mode=release").unwrap();
    });
    assert!(result.is_err());
    reject(
        "12",
        "对 File::create / write_all 等可容错 IO 操作直接 unwrap，会把可处理错误转为 panic 并导致程序异常退出；应使用 match 或 ? 显式处理",
    );
}
