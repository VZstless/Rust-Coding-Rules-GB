//! 命令行入口：打印国标规则清单，或检查指定 Rust 源文件。
//! 版权：测试用例；功能：展示规则映射与运行自定义检查；作者：Rust-Coding-Rules-GB；日期：2026-01-01

use std::process::ExitCode;

use rust_coding_rules_gb::gb_lint::lint_source;
use rust_coding_rules_gb::rules::all_rules;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        println!("SJ/T Rust 编码规则映射（共 {} 条）：", all_rules().len());
        for rule in all_rules() {
            println!(
                "规则 {:<6} {}\n    落地: {}\n    用例: {}",
                rule.id, rule.requirement, rule.enforcement, rule.test_file
            );
        }
        return ExitCode::SUCCESS;
    }

    let mut failed = false;
    for path in args {
        let source = match std::fs::read_to_string(&path) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("无法读取 {path}: {e}");
                failed = true;
                continue;
            },
        };
        for v in lint_source(&source) {
            println!("{path}: {v}");
            failed = true;
        }
    }
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
