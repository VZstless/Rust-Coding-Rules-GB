//! 第 9 章 表达式与流程控制测试用例。
//! 版权：测试用例；功能：验证 9.1~9.3
//! 判断取值、循环退出与运算优先级规则；作者：Rust-Coding-Rules-GB；日期：2026-01-01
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
#![allow(clippy::print_stdout)]

mod common;
use common::reject;

#[test]
fn rule_9_1_let_else_merge_check_and_extract() {
    let opt: Option<i32> = Some(42);
    let Some(value) = opt else {
        return;
    };
    assert_eq!(value, 42);
}

#[test]
#[should_panic(expected = "不符合国标 规则 9.1")]
fn rule_9_1_reject_check_then_unwrap() {
    // 反例：先 is_some() 再 unwrap()，判断与取值分离；状态若在中间变化会 panic。
    let opt: Option<i32> = Some(42);
    #[allow(clippy::unnecessary_unwrap, clippy::manual_let_else)]
    if opt.is_some() {
        let value = opt.unwrap();
        assert_eq!(value, 42);
    }
    // 适配不可编译/易错情形：模拟判断后值被修改为 None 导致 unwrap panic。
    let result = std::panic::catch_unwind(|| {
        let mut opt: Option<i32> = Some(42);
        if opt.is_some() {
            opt = None;
            opt.unwrap()
        } else {
            0
        }
    });
    assert!(result.is_err());
    reject(
        "9.1",
        "if opt.is_some() { opt.unwrap() } 将判断与取值分离，若值在期间变化会触发 panic；应使用 let Some(value) = opt else { ... } 合并处理",
    );
}

#[test]
fn rule_9_2_loop_and_recursion_safe_exit() {
    fn find_index(nums: &[i32], target: i32) -> Option<usize> {
        let mut index: usize = 0;
        while index < nums.len() {
            if nums[index] == target {
                return Some(index);
            }
            index += 1;
        }
        None
    }
    fn sum_to(n: u32) -> u32 {
        if n == 0 {
            return 0;
        }
        n + sum_to(n - 1)
    }
    assert_eq!(find_index(&[10, 20, 30], 20), Some(1));
    assert_eq!(find_index(&[10, 20, 30], 99), None);
    assert_eq!(sum_to(10), 55);
}

#[test]
#[should_panic(expected = "不符合国标 规则 9.2")]
fn rule_9_2_reject_continue_without_progress() {
    // 反例原样运行会无限循环；这里加安全计数器模拟并证明循环变量未推进。
    fn bounded_process(data: &[i32]) -> (usize, bool) {
        let mut i: usize = 0;
        let mut guard: usize = 0;
        let mut stuck = false;
        while i < data.len() {
            guard += 1;
            if guard > 3 {
                stuck = true;
                break;
            }
            if data[i] < 0 {
                continue; // 未推进循环变量 i
            }
            i += 1;
        }
        (i, stuck)
    }
    let (index, stuck) = bounded_process(&[-1, 2, 3]);
    assert!(stuck);
    assert_eq!(index, 0);

    let src = r#"
fn process(data: &[i32]) {
    let mut i = 0;
    while i < data.len() {
        if data[i] < 0 {
            continue;
        }
        i += 1;
    }
}
"#;
    let violations = rust_coding_rules_gb::check_source(src);
    assert!(violations.iter().any(|v| v.rule == "9.2"));
    reject(
        "9.2",
        "循环体在 continue 分支未推进 i，遇到负数元素会永不终止；所有执行路径都应推进状态或安全退出",
    );
}

#[test]
fn rule_9_3_parentheses_operator_precedence_good() {
    let a = (1 << 2) + 3;
    assert_eq!(a, 7);
    let b = (-1i32).abs();
    assert_eq!(b, 1);
}

#[test]
#[should_panic(expected = "不符合国标 规则 9.3")]
fn rule_9_3_reject_ambiguous_precedence() {
    // 反例：实际先算 2 + 3 再左移。
    #[allow(clippy::precedence)]
    let a = 1 << 2 + 3;
    assert_eq!(a, 32);
    // 反例：实际先取 abs 再取负。
    #[allow(clippy::precedence)]
    let b = -1i32.abs();
    assert_eq!(b, -1);
    reject(
        "9.3",
        "1 << 2 + 3 与 -1i32.abs() 容易被误读，且实际运算顺序可能违背作者本意；应写成 (1 << 2) + 3 与 (-1i32).abs()",
    );
}
