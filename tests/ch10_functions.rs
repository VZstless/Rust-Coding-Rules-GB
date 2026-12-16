//! 第 10 章 函数测试用例。
//! 版权：测试用例；功能：验证 10.1~10.4 参数传递、Result、must_use 与 extern ABI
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
#![allow(clippy::indexing_slicing)]
#![allow(clippy::unwrap_used)]
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]
#![allow(clippy::print_stdout)]
#![allow(clippy::cast_possible_truncation)]

mod common;
use common::reject;

use std::ffi::CString;
use std::mem;
use std::os::raw::c_char;

#[test]
fn rule_10_1_pass_large_types_by_reference_good() {
    fn print_str(s: &str) -> usize {
        s.len()
    }

    let my_str = String::from("Hello, world!");
    assert_eq!(print_str(&my_str), 13);
    assert_eq!(my_str, "Hello, world!");

    #[allow(dead_code)]
    struct LargeStruct {
        data: [i32; 1000],
    }
    fn init_large_struct(large: &mut LargeStruct) {
        for (i, elem) in large.data.iter_mut().enumerate() {
            *elem = i as i32;
        }
    }
    let mut large = LargeStruct { data: [0; 1000] };
    init_large_struct(&mut large);
    for i in 0..10 {
        assert_eq!(large.data[i], i as i32);
    }
}

#[test]
#[should_panic(expected = "不符合国标 规则 10.1")]
fn rule_10_1_reject_pass_large_type_by_value() {
    // 反例：按值传递整个 [i32; 1000] 数组，造成 4000 字节复制。
    #[allow(clippy::large_types_passed_by_value, clippy::needless_pass_by_value)]
    fn pass_by_value(arr: [i32; 1000]) -> usize {
        mem::size_of_val(&arr)
    }
    fn pass_by_reference(arr: &[i32; 1000]) -> usize {
        mem::size_of_val(&arr)
    }
    let arr: [i32; 1000] = [0; 1000];
    assert_eq!(pass_by_value(arr), 4000);
    assert_eq!(pass_by_reference(&arr), 8);
    reject(
        "10.1",
        "大对象按值传递会复制整个数组（4000 字节），而传引用仅复制指针（8 字节）；应使用 &[i32] / &mut T 避免大内存复制",
    );
}

#[test]
fn rule_10_2_result_for_success_failure() {
    fn divide(dividend: i32, divisor: i32) -> Result<i32, String> {
        if divisor == 0 {
            Err("Cannot divide by zero".to_string())
        } else {
            Ok(dividend / divisor)
        }
    }
    assert_eq!(divide(10, 2), Ok(5));
    match divide(10, 0) {
        Ok(result) => assert_eq!(result, 0),
        Err(e) => assert!(e.contains("zero")),
    }
}

#[test]
#[should_panic(expected = "不符合国标 规则 10.2")]
fn rule_10_2_reject_bool_for_fallible_api() {
    // 反例：用 bool 承载成功/失败语义会丢失错误信息，调用方也容易忽略失败。
    fn divide_bad(dividend: i32, divisor: i32) -> bool {
        if divisor == 0 {
            false
        } else {
            dividend / divisor > 0
        }
    }
    assert!(!divide_bad(10, 0));
    reject(
        "10.2",
        "具有成功失败语义的函数应返回 Result<T, E> 显式承载错误信息；仅返回 bool 会丢失错误原因并诱导调用方忽略失败",
    );
}

#[must_use = "该结构体承载接口返回结果，忽略会丢失状态码、业务数据/错误信息"]
#[derive(Debug, Clone)]
struct BusinessResponse {
    code: u32,
    msg: String,
    data: Option<String>,
}

impl BusinessResponse {
    fn new(code: u32, msg: &str, data: Option<&str>) -> Self {
        Self {
            code,
            msg: msg.to_string(),
            data: data.map(|s| s.to_string()),
        }
    }
    fn success(data: &str) -> Self {
        Self::new(200, "操作成功", Some(data))
    }
    fn error(code: u32, msg: &str) -> Self {
        Self::new(code, msg, None)
    }
}

#[allow(clippy::needless_pass_by_value)]
fn get_user_info(user_id: u64) -> BusinessResponse {
    if user_id == 0 {
        BusinessResponse::error(400, "用户ID不合法")
    } else {
        BusinessResponse::success(&format!("用户{user_id}的信息：name=test, age=20"))
    }
}

#[test]
fn rule_10_3_must_use_positive_usage() {
    let res = get_user_info(10086);
    assert_eq!(res.code, 200);
    let _ = get_user_info(0);
    let _ = BusinessResponse::new(200, "忽略无影响的结果", None);
    let explicitly_ignored = BusinessResponse::success("测试数据");
    assert_eq!(explicitly_ignored.code, 200);
    let _ = explicitly_ignored;
}

#[test]
#[should_panic(expected = "不符合国标 规则 10.3")]
#[allow(unused_must_use)]
fn rule_10_3_reject_ignore_must_use_return() {
    // 反例：隐式忽略带 #[must_use] 的返回值会触发编译警告，可能丢失状态码/错误信息。
    BusinessResponse::success("测试数据");
    BusinessResponse::error(500, "服务器内部错误");
    get_user_info(10086);
    reject(
        "10.3",
        "忽略 #[must_use] 标记的返回值会丢失业务状态码/错误信息；应显式使用结果，确有理由忽略时用 let _ = 接收",
    );
}

#[test]
fn rule_10_4_extern_explicit_abi_good() {
    // # Safety
    // strlen 是 C 标准库函数，传入的 CString 指针在调用期间有效且以 NUL 结尾。
    unsafe extern "C" {
        fn strlen(s: *const c_char) -> usize;
    }
    let s = CString::new("hello world").expect("CString::new 不应失败");
    // # Safety
    // s 是有效的 NUL 结尾 C 字符串。
    let len = unsafe { strlen(s.as_ptr()) };
    assert_eq!(len, 11);
}

#[test]
#[should_panic(expected = "不符合国标 规则 10.4")]
fn rule_10_4_reject_missing_abi() {
    let rustfmt_config = std::fs::read_to_string("rustfmt.toml").expect("rustfmt.toml");
    let cargo_config = std::fs::read_to_string("Cargo.toml").expect("Cargo.toml");
    assert!(rustfmt_config.contains("force_explicit_abi = true"));
    assert!(cargo_config.contains("missing_abi = \"deny\""));
    reject(
        "10.4",
        "unsafe extern { fn strlen(...); } 未指定 ABI，依赖编译器默认规则且降低可读性；应写 unsafe extern \"C\" { ... }",
    );
}
