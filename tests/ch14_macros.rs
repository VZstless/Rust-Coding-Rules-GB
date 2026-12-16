//! 第 14 章 宏测试用例。
//! 版权：测试用例；功能：验证 14.1~14.6 过程宏卫生性、声明宏参数化、绝对路径与 $crate
//! 规则；作者：Rust-Coding-Rules-GB；日期：2026-01-01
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
fn rule_14_1_proc_macro_hygiene_good() {
    let _my_hygienic_x: i32 = 1;
    gb_proc_macros::my_hygienic_macro!();
    // 宏内独立作用域定义的 _my_hygienic_x 不破坏外部同名变量。
    assert_eq!(_my_hygienic_x, 1);

    let bad = r#"
use quote::quote;
#[proc_macro]
pub fn bad_macro(_input: TokenStream) -> TokenStream {
    let expanded = quote! {
        let x = 1;
        println!("{}", x);
    };
    expanded.into()
}
"#;
    let violations = rust_coding_rules_gb::check_source(bad);
    assert!(violations.iter().any(|v| v.rule == "14.1"));
}

#[test]
#[allow(unused_variables)]
fn rule_14_2_macro_explicit_interaction() {
    macro_rules! overwrite_var {
        ($var_name:ident) => {
            let $var_name = 99;
            println!("宏内覆盖后的 {}: {}", stringify!($var_name), $var_name);
        };
    }
    let x = 10;
    overwrite_var!(x);
    // ident 片段携带调用处语法上下文，宏内 let x = 99 遮蔽了外部 x。
    assert_eq!(x, 99);
}

#[test]
fn rule_14_3_macro_parameterized_identifiers_good() {
    macro_rules! generic_ref {
        ($lt:lifetime, $gen:ty, $name:ident, $val:expr) => {
            let $name: &$lt $gen = &$val;
            println!(
                "生存期：{}，泛型类型：{}，变量{}={:?}",
                stringify!($lt),
                stringify!($gen),
                stringify!($name),
                $name
            );
        };
    }

    let num: i32 = 100;
    generic_ref!('_, i32, num_ref, num);
    assert_eq!(*num_ref, 100);

    let text: &str = "hello rust";
    generic_ref!('static, str, text_ref, *text);
    assert_eq!(text_ref, "hello rust");

    let vec = vec![1, 2, 3];
    generic_ref!('_, Vec<i32>, vec_ref, vec);
    assert_eq!(vec_ref.len(), 3);

    macro_rules! generic_ref2 {
        ($val:expr, $l:lifetime, $t:ty) => {{
            fn wrap<$l, T>(v: &$l T) -> &$l T {
                v
            }
            let result = wrap::<$t>($val);
            println!("带参数宏结果：{:?}", result);
            result
        }};
    }
    let x = 42;
    let r = generic_ref2!(&x, 'a, i32);
    assert_eq!(*r, 42);
    let s = "hello";
    let rs = generic_ref2!(&s, 'b, &str);
    assert_eq!(*rs, "hello");
}

#[test]
#[should_panic(expected = "不符合国标 规则 14.3")]
fn rule_14_3_reject_hardcoded_macro_identifiers() {
    // 反例：宏内硬编码泛型 T 并在调用处显式指定 ::<T>，原代码编译报错
    // “cannot find type T in this scope”；这里仅定义不调用以通过编译。
    #[allow(unused_macros)]
    macro_rules! hardcoded_bad {
        ($val:expr) => {{
            fn wrap<'a, T>(v: &'a T) -> &'a T {
                v
            }
            let _r = wrap::<T>($val);
            println!("{:?}", _r);
        }};
    }
    let src = r#"
macro_rules! hardcoded_bad {
    ($val:expr) => {{
        fn wrap<'a, T>(v: &'a T) -> &'a T { v }
        let _r = wrap::<T>($val);
    }};
}
"#;
    let violations = rust_coding_rules_gb::check_source(src);
    assert!(violations.iter().any(|v| v.rule == "14.3"));
    reject(
        "14.3",
        "宏内硬编码泛型标识符 T 并显式写 wrap::<T>，T 属于宏展开的隔离标识符，外部无法提供类型实参而编译失败；应把类型/标识符作为宏参数传入",
    );
}

#[test]
fn rule_14_4_macro_absolute_paths_good() {
    macro_rules! create_vec_abs {
        ($($val:expr),*) => {{
            let mut v = ::std::vec::Vec::new();
            $(v.push($val);)*
            v
        }};
    }
    let v1 = create_vec_abs!(1, 2, 3);
    assert_eq!(v1, vec![1, 2, 3]);
    #[allow(clippy::wildcard_imports, unused_imports)]
    {
        use std::prelude::v1::*;
        let v2 = create_vec_abs!(4, 5, 6);
        assert_eq!(v2, vec![4, 5, 6]);
    }
}

#[test]
#[should_panic(expected = "不符合国标 规则 14.4")]
fn rule_14_4_reject_macro_relative_paths() {
    // 反例 1：宏内使用 HashMap::new() 相对路径，调用处未导入 HashMap 时编译失败。
    #[allow(unused_macros)]
    macro_rules! new_map {
        () => {
            HashMap::new()
        };
    }
    // 反例 2：宏内使用 std::vec::Vec 相对路径，调用处同名模块 std 会错误绑定。
    #[allow(unused_macros)]
    macro_rules! create_vec_alias {
        ($($val:expr),*) => {{
            let mut v = std::vec::Vec::new();
            $(v.push($val);)*
            v
        }};
    }
    let src = "macro_rules! new_map { () => { HashMap::new() }; }";
    let violations = rust_coding_rules_gb::check_source(src);
    assert!(violations.iter().any(|v| v.rule == "14.4"));
    reject(
        "14.4",
        "宏内以相对路径引用 HashMap/std::vec::Vec，路径在调用处解析，易因缺少导入或同名模块导致编译失败/行为异常；应使用 ::std::... 绝对路径",
    );
}

#[test]
fn rule_14_5_macro_export_good() {
    mod utils {
        #[macro_export]
        macro_rules! inner_helper {
            ($x:expr) => {
                $x * 2
            };
        }
    }
    assert_eq!(inner_helper!(5), 10);
}

#[test]
fn rule_14_6_crate_path_macro_good() {
    // 跨块包使用 use 块包名::宏名 导入（见 gb-macro-crate）。
    use gb_macro_crate::helped;
    assert_eq!(helped!(1, 2, 3, 4, 5, 1, 1, 1, 3, 8, 9, 0), 9);
    assert_eq!(gb_macro_crate::helper!(3, 8), 8);

    let bad = r#"
#[macro_export]
macro_rules! helped {
    () => { helper!() };
}
#[macro_export]
macro_rules! helper {
    () => { "help" };
}
"#;
    let violations = rust_coding_rules_gb::check_source(bad);
    assert!(violations.iter().any(|v| v.rule == "14.6"));
}

#[test]
#[should_panic(expected = "不符合国标 规则 14.6")]
fn rule_14_6_reject_bare_macro_call() {
    // 跨块包调用时未写 $crate::helper!，原代码在块包 b 中编译报错找不到 helper。
    let src = r#"
#[macro_export]
macro_rules! helped {
    () => { helper!() };
}
#[macro_export]
macro_rules! helper {
    () => { ("help") };
}
"#;
    let violations = rust_coding_rules_gb::check_source(src);
    assert!(violations.iter().any(|v| v.rule == "14.6"));
    reject(
        "14.6",
        "同块包宏 helped 内部直接调用 helper!() 未带 $crate:: 前缀，跨块包展开时会在调用方作用域查找失败；应写 $crate::helper!()",
    );
}
