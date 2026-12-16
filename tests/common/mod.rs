//! 测试公共辅助函数。
//! 版权：测试用例；功能：统一输出反例违反国标的原因；作者：Rust-Coding-Rules-GB；日期：2026-01-01

/// 反例统一出口：通过 panic 让测试“通过编译”并直接输出违反国标的条款与原因。
// 测试中需要 panic 来展示反例不符合国标的原因。
#[allow(clippy::panic)]
pub fn reject(rule: &str, why: &str) -> ! {
    panic!("不符合国标 规则 {rule}: {why}");
}
