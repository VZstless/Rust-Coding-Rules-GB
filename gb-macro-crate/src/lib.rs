//! 规则 14.5/14.6 正例：同块包宏使用 $crate::宏名，跨块包使用 use 块包名::宏名。
//! 版权：测试用例；功能：提供跨块包宏测试；作者：Rust-Coding-Rules-GB；日期：2026-01-01

/// 计算多个数值的最大值，内部通过 `$crate::helper!` 调用同块包宏。
#[macro_export]
macro_rules! helped {
    ($($a:expr),*) => {{
        let mut max = i32::MIN;
        $(max = $crate::helper!(max, $a);)*
        max
    }};
}

/// 比较两个表达式并返回较大值。
#[macro_export]
macro_rules! helper {
    ($a:expr, $b:expr) => {{ if $a >= $b { $a } else { $b } }};
}
