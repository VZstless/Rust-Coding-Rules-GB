//! `gb-clippy`：按国标条款检查 Rust 源文件的自定义 Clippy 风格工具。
//! 版权：测试用例；功能：扫描文件并报告 gb::规则号
//! 违规；作者：Rust-Coding-Rules-GB；日期：2026-01-01

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use rust_coding_rules_gb::gb_lint::lint_source;

fn collect_rs(path: &Path, out: &mut Vec<PathBuf>) {
    if path.is_file() {
        if path.extension().is_some_and(|e| e == "rs") {
            out.push(path.to_path_buf());
        }
        return;
    }
    let Ok(entries) = std::fs::read_dir(path) else {
        return;
    };
    for entry in entries.flatten() {
        collect_rs(&entry.path(), out);
    }
}

fn main() -> ExitCode {
    let mut files = Vec::new();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let roots: Vec<PathBuf> = if args.is_empty() {
        vec![PathBuf::from("src")]
    } else {
        args.iter().map(PathBuf::from).collect()
    };
    for root in &roots {
        collect_rs(root, &mut files);
    }

    let mut violations = 0usize;
    for file in files {
        let Ok(source) = std::fs::read_to_string(&file) else {
            continue;
        };
        for v in lint_source(&source) {
            println!("{}: {v}", file.display());
            violations = violations.saturating_add(1);
        }
    }

    if violations == 0 {
        println!("gb-clippy: 未发现违规定义规则");
        ExitCode::SUCCESS
    } else {
        eprintln!("gb-clippy: 发现 {violations} 处违规");
        ExitCode::FAILURE
    }
}
