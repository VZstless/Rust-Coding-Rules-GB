//! 第 11 章 泛型与特型测试用例。
//! 版权：测试用例；功能：验证 11.1~11.6
//! 特型一致性、职责与泛型约束规则；作者：Rust-Coding-Rules-GB；日期：2026-01-01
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

mod common;
use common::reject;

use std::collections::hash_map::DefaultHasher;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;

#[derive(Debug, Hash, PartialEq, Eq)]
struct Employee {
    uid: u32,
    name: String,
}

#[derive(Debug, Eq)]
struct EmployeeManual {
    uid: u32,
    name: String,
}

impl PartialEq for EmployeeManual {
    fn eq(&self, other: &Self) -> bool {
        self.uid == other.uid
    }
}

impl Hash for EmployeeManual {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.uid.hash(state);
    }
}

fn hash_of<T: Hash>(value: &T) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

#[test]
fn rule_11_1_eq_hash_consistency_good() {
    let a = Employee {
        uid: 1,
        name: "alice".to_string(),
    };
    let b = Employee {
        uid: 1,
        name: "alice".to_string(),
    };
    assert_eq!(a, b);
    assert_eq!(hash_of(&a), hash_of(&b));

    let c = EmployeeManual {
        uid: 7,
        name: "x".to_string(),
    };
    let d = EmployeeManual {
        uid: 7,
        name: "y".to_string(),
    };
    // 手动实现 PartialEq 与 Hash 均基于 uid，保持一致。
    assert_eq!(c, d);
    assert_eq!(hash_of(&c), hash_of(&d));
}

#[test]
#[should_panic(expected = "不符合国标 规则 11.1")]
fn rule_11_1_reject_eq_hash_inconsistency() {
    #[derive(Debug, Hash, Eq)]
    struct BadEmployee {
        uid: u32,
        name: String,
    }
    #[allow(clippy::derived_hash_with_manual_eq)]
    impl PartialEq for BadEmployee {
        fn eq(&self, other: &Self) -> bool {
            self.uid == other.uid
        }
    }
    let a = BadEmployee {
        uid: 1,
        name: "a".to_string(),
    };
    let b = BadEmployee {
        uid: 1,
        name: "b".to_string(),
    };
    assert_eq!(a, b);
    // 相等但 Hash 基于 uid+name，散列值不同，违反 k1 == k2 => hash(k1) == hash(k2)。
    assert_ne!(hash_of(&a), hash_of(&b));
    reject(
        "11.1",
        "derive(Hash) 基于 uid 与 name 计算散列，而手动 PartialEq 仅比较 uid，导致相等对象散列值不同，使用 HashMap/HashSet 时行为异常",
    );
}

#[test]
fn rule_11_2_trait_single_responsibility_good() {
    trait GbClone: Sized {
        fn clone_gb(&self) -> Self;
        fn clone_from_gb(&mut self, source: &Self) {
            *self = source.clone_gb();
        }
    }
    #[derive(Debug, PartialEq)]
    struct Point {
        x: i32,
        y: i32,
    }
    impl GbClone for Point {
        fn clone_gb(&self) -> Self {
            Self {
                x: self.x,
                y: self.y,
            }
        }
    }
    let mut p = Point { x: 1, y: 2 };
    let q = p.clone_gb();
    p.clone_from_gb(&q);
    assert_eq!(p, q);
}

#[test]
#[should_panic(expected = "不符合国标 规则 11.2")]
fn rule_11_2_reject_trait_multiple_responsibilities() {
    // 反例：DataProcessor 同时承担持久化与格式化两项职责。
    trait DataProcessor {
        fn save_to_file(&self, path: &str) -> std::io::Result<()>;
        fn to_json(&self) -> String;
    }
    struct Dummy;
    impl DataProcessor for Dummy {
        fn save_to_file(&self, _path: &str) -> std::io::Result<()> {
            Ok(())
        }
        fn to_json(&self) -> String {
            "{}".to_string()
        }
    }
    let d = Dummy;
    assert_eq!(d.to_json(), "{}");
    reject(
        "11.2",
        "DataProcessor 混合了数据持久化与数据格式化两项职责，仅需格式化的类型也被迫实现持久化方法；应拆分为两个单一职责特型",
    );
}

#[test]
fn rule_11_3_trait_default_impl_good() {
    trait GetString {
        fn get_str(&self) -> &str;
    }
    trait StringProcessor: GetString {
        fn print_upper(&self) -> String {
            let upper = self.get_str().to_uppercase();
            println!("大写结果：{upper}");
            upper
        }
    }
    struct Text(String);
    impl GetString for Text {
        fn get_str(&self) -> &str {
            &self.0
        }
    }
    impl StringProcessor for Text {}

    trait GbRead {
        fn fill_buf(&mut self) -> Result<&[u8], ()>;
    }
    trait GbBufRead: GbRead {
        fn has_data_left(&mut self) -> Result<bool, ()> {
            self.fill_buf().map(|b| !b.is_empty())
        }
    }
    struct Buf(Vec<u8>);
    impl GbRead for Buf {
        fn fill_buf(&mut self) -> Result<&[u8], ()> {
            Ok(&self.0)
        }
    }
    impl GbBufRead for Buf {}

    let text = Text("hello".to_string());
    assert_eq!(text.print_upper(), "HELLO");
    let mut buf = Buf(vec![1, 2, 3]);
    assert_eq!(buf.has_data_left(), Ok(true));
}

#[test]
#[should_panic(expected = "不符合国标 规则 11.3")]
fn rule_11_3_reject_default_impl_external_dependency() {
    fn external_helper() -> usize {
        1
    }
    trait BadDefault {
        fn value(&self) -> usize {
            external_helper()
        }
    }
    struct S;
    impl BadDefault for S {}
    assert_eq!(S.value(), 1);
    let src = "trait T { fn v(&self) -> usize { external_helper() } }";
    let violations = rust_coding_rules_gb::check_source(src);
    assert!(violations.iter().any(|v| v.rule == "11.3"));
    reject(
        "11.3",
        "特型默认实现调用了外部自由函数 external_helper，引入隐式外部依赖；默认实现应仅使用自身/超特型方法或标准库函数",
    );
}

#[test]
#[should_panic(expected = "不符合国标 规则 11.4")]
fn rule_11_4_reject_unnecessary_supertrait() {
    trait GetString {
        fn get_str(&self) -> &str;
    }
    // 反例：Unrelated 并未使用 GetString 的 get_str，却强制实现者依赖 GetString。
    trait Unrelated: GetString {
        fn id(&self) -> u32;
    }
    struct S;
    impl GetString for S {
        fn get_str(&self) -> &str {
            "s"
        }
    }
    impl Unrelated for S {
        fn id(&self) -> u32 {
            1
        }
    }
    assert_eq!(S.id(), 1);
    reject(
        "11.4",
        "Unrelated 的方法并不需要 GetString::get_str，添加多余超特型会迫使所有实现者实现无关方法；应仅保留必需的超特型",
    );
}

fn print_to_string<T: ToString>(t: T) -> String {
    t.to_string()
}

trait Adapter<T> {
    fn offset() -> usize;
}

struct ListHead<T, A: Adapter<T>> {
    _marker: PhantomData<(T, A)>,
}

impl<T, A: Adapter<T>> ListHead<T, A> {
    fn owner_offset(&self) -> usize {
        A::offset()
    }
}

struct DummyAdapter;
impl Adapter<u32> for DummyAdapter {
    fn offset() -> usize {
        16
    }
}

#[test]
fn rule_11_5_necessary_trait_bounds_good() {
    assert_eq!(print_to_string(123), "123");
    let head: ListHead<u32, DummyAdapter> = ListHead {
        _marker: PhantomData,
    };
    assert_eq!(head.owner_offset(), 16);
}

#[test]
#[should_panic(expected = "不符合国标 规则 11.5")]
fn rule_11_5_reject_redundant_trait_bounds() {
    // 反例：函数体只调用 to_string，却额外要求 Debug + Clone。
    fn print_to_string_bad<T: ToString + fmt::Debug + Clone>(t: T) -> String {
        println!("{}", t.to_string());
        t.to_string()
    }
    assert_eq!(print_to_string_bad("x"), "x");
    let src = "fn print_to_string<T: ToString + std::fmt::Debug + Clone>(t: T) { println!(\"{}\", t.to_string()); }";
    let violations = rust_coding_rules_gb::check_source(src);
    assert!(violations.iter().any(|v| v.rule == "11.5"));
    reject(
        "11.5",
        "函数只需 ToString 约束；额外的 Debug + Clone 是冗余约束，会无谓缩小函数可接受的类型范围",
    );
}

struct UserId(String);

impl From<&str> for UserId {
    fn from(value: &str) -> Self {
        Self(value.to_string())
    }
}
impl From<String> for UserId {
    fn from(value: String) -> Self {
        Self(value)
    }
}

fn register<T: Into<UserId>>(id: T) -> String {
    let user_id: UserId = id.into();
    user_id.0
}

#[test]
fn rule_11_6_from_and_into_good() {
    assert_eq!(register("alice"), "alice");
    assert_eq!(register(String::from("bob")), "bob");
}

#[test]
#[should_panic(expected = "不符合国标 规则 11.6")]
fn rule_11_6_reject_from_generic_bound() {
    // 反例：泛型限界只写 From<&str>，限制转换方向。
    fn register_bad<T: for<'a> From<&'a str>>(id: T) -> T {
        let _ = id;
        T::from("alice")
    }
    let id = register_bad::<UserId>(UserId("bob".to_string()));
    assert_eq!(id.0, "alice");
    let src = "fn register<T: From<&str>>(id: T) { let _ = T::from(\"alice\"); }";
    let violations = rust_coding_rules_gb::check_source(src);
    assert!(violations.iter().any(|v| v.rule == "11.6"));
    reject(
        "11.6",
        "泛型限界应使用 Into<UserId> 而非 From<&str>，否则调用方只能传实现特定 From 的类型，削弱接口灵活性",
    );
}
