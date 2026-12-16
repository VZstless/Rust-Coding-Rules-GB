//! 第 6 章 标识符命名测试用例。
//! 版权：测试用例；功能：验证 6.1~6.4 正例与反例；作者：Rust-Coding-Rules-GB；日期：2026-01-01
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

mod common;
use common::reject;

#[test]
fn rule_6_1_boolean_affirmative_good() {
    let is_valid: bool = true;
    let has_items: bool = false;
    assert!(is_valid);
    assert!(!has_items);
    // 自定义 lint 会识别否定式命名，见 tests/custom_lints.rs
    let src = "fn is_not_valid() -> bool { false }";
    let violations = rust_coding_rules_gb::check_source(src);
    assert!(violations.iter().any(|v| v.rule == "6.1"));
}

#[test]
#[should_panic(expected = "不符合国标 规则 6.1")]
fn rule_6_1_boolean_negative_naming_rejected() {
    // 反例：is_not_valid 是否定形式，实际运行无错误，但命名违反 6.1 c)
    fn is_not_valid() -> bool {
        false
    }
    assert!(!is_not_valid());
    reject(
        "6.1",
        "布尔型函数/变量应使用肯定形式（如 is_valid），is_not_valid 这类否定命名语义不清且易双重否定",
    );
}

#[test]
fn rule_6_2_naming_conventions() {
    const MAX_CONNECTIONS: u32 = 128;
    struct UserInfo {
        user_name: String,
    }
    impl UserInfo {
        fn new(user_name: &str) -> Self {
            Self {
                user_name: user_name.to_string(),
            }
        }
        fn with_default_config() -> Self {
            Self::new("default")
        }
        fn from_string(user_name: String) -> Self {
            Self { user_name }
        }
        #[allow(dead_code)]
        fn calculate_total_price(&self) -> usize {
            self.user_name.len()
        }
    }
    fn print_error_message(msg: &str) -> &str {
        msg
    }

    let info = UserInfo::new("alice");
    assert_eq!(info.user_name, "alice");
    assert_eq!(UserInfo::with_default_config().user_name, "default");
    assert_eq!(UserInfo::from_string("bob".to_string()).user_name, "bob");
    assert_eq!(print_error_message("ok"), "ok");
    assert_eq!(MAX_CONNECTIONS, 128);
}

#[test]
fn rule_6_2_constructor_prefix_custom_lint() {
    let src = "struct S; impl S { fn create() -> Self { S } }";
    let violations = rust_coding_rules_gb::check_source(src);
    assert!(violations.iter().any(|v| v.rule == "6.2"));
}

#[test]
fn rule_6_3_generic_and_lifetime_naming() {
    struct VmPrinter<'a, 'b> {
        first: &'a str,
        second: &'b str,
    }
    fn addr_eq<T, U>(_p: *const T, _q: *const U) -> bool {
        true
    }
    fn extend_from_within<R>(src: R) -> R
    where
        R: Clone,
    {
        src
    }
    fn split_array_ref<T, const N: usize, const M: usize>(input: &[T; N]) -> (&[T], &[T]) {
        input.split_at(M)
    }

    let printer = VmPrinter {
        first: "a",
        second: "b",
    };
    assert_eq!(printer.first, "a");
    assert!(addr_eq(&1u8, &2u16));
    assert_eq!(extend_from_within(5u32), 5);
    let arr = [1, 2, 3];
    let (left, right) = split_array_ref::<i32, 3, 2>(&arr);
    assert_eq!(left, &[1, 2]);
    assert_eq!(right, &[3]);

    let src = "fn bad<lower>(x: lower) -> lower { x }";
    let violations = rust_coding_rules_gb::check_source(src);
    assert!(violations.iter().any(|v| v.rule == "6.3"));
}

#[test]
fn rule_6_4_as_borrow_to_borrow() {
    #[derive(Debug)]
    struct X;

    impl X {
        fn as_str(&self) -> &'static str {
            "X"
        }
    }

    let x = X;
    let result = x.as_str();
    assert_eq!(result, "X");
    println!("{}", result);
    println!("{:?}", x);
    drop(x);
    assert_eq!(result, "X");
}

#[test]
fn rule_6_4_to_borrow_to_owned() {
    #[derive(Debug)]
    struct X();

    static S: &str = "str";

    impl X {
        fn to_my_string(&self) -> String {
            S.to_string()
        }
    }

    let x = X();
    let result = x.to_my_string();
    assert_eq!(result, "str");
    println!("{result}");
    println!("{x:?}");
    let _ = x;
}

#[test]
fn rule_6_4_into_owned_to_owned() {
    #[derive(Debug)]
    struct X();

    static S: &str = "str";

    impl X {
        fn into_my_string(self) -> String {
            S.to_string()
        }
    }

    let x = X();
    let result = x.into_my_string();
    assert_eq!(result, "str");
}

#[test]
#[should_panic(expected = "不符合国标 规则 6.4")]
fn rule_6_4_reject_as_by_value() {
    #[derive(Debug)]
    struct X();

    impl X {
        #[allow(clippy::wrong_self_convention)]
        fn as_str(self) -> &'static str {
            "str"
        }
    }

    let mut x = Some(X());
    // 适配不可编译反例：用 Option::take 表达“所有权被移走，x 不再可用”
    let result = x.take().map(|v| v.as_str());
    assert_eq!(result, Some("str"));
    assert!(x.is_none());
    reject(
        "6.4",
        "as_ 前缀表示“借用->借用”，应为 &self；此处 self 按值传递导致所有权转移，调用后 x 不可再用（原反例编译报错 value used here after move）",
    );
}

#[test]
#[should_panic(expected = "不符合国标 规则 6.4")]
fn rule_6_4_reject_to_mut_ref() {
    struct X;
    static S: &str = "str";
    impl X {
        #[allow(clippy::wrong_self_convention)]
        fn to_my_string(&mut self) -> String {
            S.to_string()
        }
    }
    // 原反例中 x 不可变会编译失败；这里声明 mut 以通过编译，再说明其设计问题
    let mut x = X;
    assert_eq!(x.to_my_string(), "str");
    reject(
        "6.4",
        "to_ 前缀表示“借用->拥有”，应使用 &self；&mut self 迫使调用方声明可变变量，与转换函数命名规则不符",
    );
}

#[test]
#[should_panic(expected = "不符合国标 规则 6.4")]
fn rule_6_4_reject_into_by_ref() {
    #[derive(Debug)]
    struct X;
    static S: &str = "str";
    impl X {
        #[allow(clippy::wrong_self_convention)]
        fn into_my_string(&self) -> String {
            S.to_string()
        }
    }
    let x = X;
    let result = x.into_my_string();
    let result1 = x.into_my_string();
    assert_eq!(result, result1);
    assert_eq!(format!("{x:?}"), "X");
    reject(
        "6.4",
        "into_ 前缀表示“拥有->拥有”，参数必须为 self 转移所有权；使用 &self 使 x 在调用后仍可多次使用，不符合 into_ 语义预期",
    );
}

#[test]
fn rule_6_4_conversion_prefix_custom_lint() {
    let src = r#"
struct X;
impl X {
    fn as_str(self) -> &'static str { "X" }
    fn to_my_string(&mut self) -> String { String::new() }
    fn into_my_string(&self) -> String { String::new() }
}
"#;
    let violations = rust_coding_rules_gb::check_source(src);
    assert!(violations.iter().filter(|v| v.rule == "6.4").count() >= 2);
}
