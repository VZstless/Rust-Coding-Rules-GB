//! 自定义 gb-clippy lint 规则测试用例。
//! 版权：测试用例；功能：验证内置 Clippy 未覆盖条款的自定义
//! lint；作者：Rust-Coding-Rules-GB；日期：2026-01-01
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

use rust_coding_rules_gb::gb_lint::lint_source;
use rust_coding_rules_gb::rules::all_rules;

const HEADER: &str = "// 版权：测试\n// 功能：国标反例\n// 作者：测试\n// 日期：2026-01-01\n";

fn has_rule(src: &str, rule: &str) -> bool {
    lint_source(src).iter().any(|v| v.rule == rule)
}

#[test]
fn custom_lint_file_header_and_tabs() {
    let good = format!("{HEADER}fn main() {{}}\n");
    assert!(!has_rule(&good, "7.4"));
    assert!(!has_rule(&good, "7.1"));
    let bad_tab = format!("{HEADER}fn main() {{\n\tlet x: i32 = 1;\n}}\n");
    assert!(has_rule(&bad_tab, "7.1"));
    assert!(has_rule("fn main() {}\n", "7.4"));
}

#[test]
fn custom_lint_rule_6_naming_and_conversion() {
    assert!(has_rule(
        &format!("{HEADER}fn is_not_ready() -> bool {{ false }}"),
        "6.1"
    ));
    assert!(has_rule(
        &format!("{HEADER}struct S; impl S {{ fn create() -> Self {{ S }} }}"),
        "6.2"
    ));
    assert!(has_rule(
        &format!("{HEADER}fn bad<lower>(x: lower) -> lower {{ x }}"),
        "6.3"
    ));
    assert!(has_rule(
        &format!("{HEADER}struct X; impl X {{ fn as_s(self) -> &'static str {{ \"X\" }} }}"),
        "6.4"
    ));
    assert!(has_rule(
        &format!("{HEADER}struct X; impl X {{ fn to_s(&mut self) -> String {{ String::new() }} }}"),
        "6.4"
    ));
    assert!(has_rule(
        &format!("{HEADER}struct X; impl X {{ fn into_s(&self) -> String {{ String::new() }} }}"),
        "6.4"
    ));
    let good = format!(
        "{HEADER}struct X; impl X {{ fn as_s(&self) -> &'static str {{ \"X\" }} fn to_s(&self) -> String {{ String::new() }} fn into_s(self) -> String {{ String::new() }} }}"
    );
    assert!(!has_rule(&good, "6.4"));
}

#[test]
fn custom_lint_rule_7_2_and_15_unsafe() {
    assert!(has_rule(
        &format!("{HEADER}fn f(p: *const i32) -> i32 {{ unsafe {{ *p }} }}"),
        "7.2"
    ));
    let good_unsafe = format!(
        "{HEADER}fn f(p: *const i32) -> i32 {{ // # Safety\n // p 有效\n unsafe {{ *p }} }}"
    );
    assert!(!has_rule(&good_unsafe, "7.2"));
    assert!(has_rule(
        &format!("{HEADER}unsafe fn f(a: Vec<i32>) -> i32 {{ a.iter().sum() }}"),
        "15.1.1"
    ));
    assert!(has_rule(
        &format!(
            "{HEADER}fn f(s: &str) -> usize {{ unsafe {{ if s.is_empty() {{ return 0; }} 1 }} }}"
        ),
        "15.1.2"
    ));
    assert!(has_rule(
        &format!("{HEADER}struct C; unsafe impl Sync for C {{}}"),
        "15.3.2"
    ));
    assert!(has_rule(
        &format!("{HEADER}static mut S: u8 = 0;"),
        "15.3.1"
    ));
}

#[test]
fn custom_lint_rule_8_1_2_predefined_constants() {
    let bad = format!(
        "{HEADER}fn f() {{ let min: i8 = -128; let max: u16 = 65535; let pi: f64 = 3.14_f64; }}"
    );
    assert!(has_rule(&bad, "8.1.2"));
    let good = format!(
        "{HEADER}fn f() {{ let min: i8 = i8::MIN; let max: u16 = u16::MAX; let pi: f64 = std::f64::consts::PI; }}"
    );
    assert!(!has_rule(&good, "8.1.2"));
}

#[test]
fn custom_lint_rule_9_2_loop_progress() {
    let bad = format!(
        "{HEADER}fn process(data: &[i32]) {{ let mut i = 0; while i < data.len() {{ if data[i] < 0 {{ continue; }} i += 1; }} }}"
    );
    assert!(has_rule(&bad, "9.2"));
    let good = format!(
        "{HEADER}fn process(data: &[i32]) {{ let mut i = 0; while i < data.len() {{ if data[i] < 0 {{ break; }} i += 1; }} }}"
    );
    assert!(!has_rule(&good, "9.2"));
}

#[test]
fn custom_lint_rule_11_traits_and_bounds() {
    assert!(has_rule(
        &format!(
            "{HEADER}fn external() -> usize {{ 1 }} trait T {{ fn v(&self) -> usize {{ external() }} }}"
        ),
        "11.3"
    ));
    assert!(has_rule(
        &format!(
            "{HEADER}fn f<T: ToString + std::fmt::Debug + Clone>(t: T) -> String {{ t.to_string() }}"
        ),
        "11.5"
    ));
    let good_bounds = format!("{HEADER}fn f<T: ToString>(t: T) -> String {{ t.to_string() }}");
    assert!(!has_rule(&good_bounds, "11.5"));
    assert!(has_rule(
        &format!("{HEADER}fn f<T: for<'a> From<&'a str>>(t: T) {{ let _ = T::from(\"x\"); }}"),
        "11.6"
    ));
}

#[test]
fn custom_lint_rule_14_macros() {
    let bad_proc =
        format!("{HEADER}fn f() {{ let _ = quote! {{ let x = 1; println!(\"{{}}\", x); }}; }}");
    assert!(has_rule(&bad_proc, "14.1"));
    let good_proc = format!(
        "{HEADER}fn f() {{ let _ = quote! {{ {{ let x = 1; println!(\"{{}}\", x); }} }}; }}"
    );
    assert!(!has_rule(&good_proc, "14.1"));

    let hardcoded = format!(
        "{HEADER}macro_rules! hardcoded_bad {{ ($val:expr) => {{{{ fn wrap<'a, T>(v: &'a T) -> &'a T {{ v }} let _r = wrap::<T>($val); }}}} }}"
    );
    assert!(has_rule(&hardcoded, "14.3"));

    let relative_path = format!("{HEADER}macro_rules! new_map {{ () => {{ HashMap::new() }}; }}");
    assert!(has_rule(&relative_path, "14.4"));
    let absolute_path = format!(
        "{HEADER}macro_rules! create_vec_abs {{ ($($val:expr),*) => {{{{ let mut v = ::std::vec::Vec::new(); $(v.push($val);)* v }}}} }}"
    );
    assert!(!has_rule(&absolute_path, "14.4"));

    let bare_call = format!(
        "{HEADER}#[macro_export] macro_rules! helped {{ () => {{ helper!() }}; }} #[macro_export] macro_rules! helper {{ () => {{ \"help\" }}; }}"
    );
    assert!(has_rule(&bare_call, "14.6"));
    let crate_call = format!(
        "{HEADER}#[macro_export] macro_rules! helped {{ () => {{ $crate::helper!() }}; }} #[macro_export] macro_rules! helper {{ () => {{ \"help\" }}; }}"
    );
    assert!(!has_rule(&crate_call, "14.6"));

    let hiding_unsafe = format!(
        "{HEADER}macro_rules! ptr_to_val_bad {{ ($ptr:expr) => {{ unsafe {{ *$ptr }} }}; }}"
    );
    assert!(has_rule(&hiding_unsafe, "15.1.7"));
}

#[test]
fn custom_lint_rule_15_2_4_and_15_4_4_text_patterns() {
    let bad_cstr = format!(
        "{HEADER}fn f(name: &str) {{ unsafe {{ greet(name.as_ptr() as *const c_char) }}; }}"
    );
    assert!(has_rule(&bad_cstr, "15.2.4"));

    let bad_drop = format!(
        "{HEADER}fn leak_password() {{ let password = String::from(\"secret123\"); let ptr = password.as_ptr(); let len = password.len(); drop(password); unsafe {{ let leaked = std::slice::from_raw_parts(ptr, len); println!(\"{{:?}}\", leaked); }} }}"
    );
    assert!(has_rule(&bad_drop, "15.4.4"));

    let bad_zero =
        format!("{HEADER}fn clear_key_insecure(buf: &mut [u8]) {{ for b in buf {{ *b = 0; }} }}");
    assert!(has_rule(&bad_zero, "15.4.4"));
    let good_zero = format!(
        "{HEADER}fn clear_secret(buf: &mut [u8]) {{ for b in buf {{ unsafe {{ std::ptr::write_volatile(b, 0); }} }} }}"
    );
    assert!(!has_rule(&good_zero, "15.4.4"));
}

#[test]
fn rules_table_covers_all_chapters() {
    let rules = all_rules();
    assert!(rules.len() >= 50);
    for prefix in [
        "6.", "7.", "8.", "9.", "10.", "11.", "12", "13", "14.", "15.",
    ] {
        assert!(
            rules.iter().any(|r| r.id.starts_with(prefix)),
            "缺少条款 {prefix}"
        );
    }
    assert!(rules.iter().any(|r| r.id == "15.4.4"));
}
