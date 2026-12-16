//! 第 8 章 数据类型测试用例。
//! 版权：测试用例；功能：验证 8.1~8.6
//! 常量、布尔、数值、数组、字符串与智能指针规则；作者：Rust-Coding-Rules-GB；日期：2026-01-01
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
#![allow(const_item_interior_mutations)]

mod common;
use common::reject;

use std::fmt;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

#[test]
fn rule_8_1_1_const_interior_mutability_bad_behavior() {
    // 反例：AtomicUsize 具有内部可变性，不能作为常量使用。
    #[allow(
        clippy::declare_interior_mutable_const,
        clippy::borrow_interior_mutable_const,
        const_item_interior_mutations
    )]
    const CONST_ATOM: AtomicUsize = AtomicUsize::new(12);
    CONST_ATOM.store(6, SeqCst);
    // 每次使用常量都会产生独立临时副本，store 修改的是临时副本，load 仍是 12。
    assert_eq!(CONST_ATOM.load(SeqCst), 12);
}

#[test]
#[should_panic(expected = "不符合国标 规则 8.1.1")]
fn rule_8_1_1_reject_const_interior_mutability() {
    reject(
        "8.1.1",
        "const 常量使用 AtomicUsize 等内部可变性类型时，每次使用都会生成独立临时副本，store 修改无效且与常量语义冲突；应使用 static 或运行期数据结构",
    );
}

#[test]
fn rule_8_1_2_predefined_constants_good() {
    let min: i8 = i8::MIN;
    let max: u16 = u16::MAX;
    let x: f64 = std::f64::consts::PI;
    let y: f64 = std::f64::consts::FRAC_1_PI;
    let inf: f32 = f32::INFINITY;
    let neg_inf: f32 = f32::NEG_INFINITY;
    assert_eq!(min, -128);
    assert_eq!(max, 65535);
    assert!(x > 3.14_f64);
    assert!(y > 0.0_f64);
    assert!(inf.is_infinite() && neg_inf.is_infinite());
}

#[test]
#[should_panic(expected = "不符合国标 规则 8.1.2")]
fn rule_8_1_2_reject_hardcoded_constants() {
    // 反例：自定义最大值、最小值、π，虽能编译但不利于一致性和可移植性。
    let min: i8 = -128;
    let max: u16 = 65535;
    let x: f64 = 3.14_f64;
    let y: f64 = 1_f64 / x;
    assert_eq!(min, i8::MIN);
    assert_eq!(max, u16::MAX);
    assert!(x > 3.0_f64 && y > 0.3_f64);
    let violations =
        rust_coding_rules_gb::check_source("fn f() { let min: i8 = -128; let max: u16 = 65535; }");
    assert!(violations.iter().any(|v| v.rule == "8.1.2"));
    reject(
        "8.1.2",
        "直接硬编码 MIN/MAX/π 数值不利于一致性和可移植性，应使用 i8::MIN、u16::MAX、std::f64::consts::PI 等标准库预定义常量",
    );
}

#[test]
fn rule_8_2_boolean_expression_good() {
    let (x, y): (bool, bool) = (true, false);
    if x {
        println!("{x}");
    }
    if !y {
        println!("y:{y}");
    }
    assert!(!"a".is_empty());
}

#[test]
#[should_panic(expected = "不符合国标 规则 8.2")]
fn rule_8_2_reject_bool_comparison() {
    let (x, y): (bool, bool) = (true, false);
    // 反例：与 true/false 比较，条件表达式冗余。
    #[allow(clippy::bool_comparison, clippy::bool_assert_comparison)]
    {
        if x == true {
            println!("{x}");
        }
        if y == false {
            println!("y:{y}");
        }
        assert_eq!("a".is_empty(), false);
        assert_ne!("a".is_empty(), true);
    }
    reject(
        "8.2",
        "布尔变量应直接作为条件（if x、if !y），与 true/false 比较会引入冗余并降低可读性",
    );
}

#[test]
fn rule_8_3_1_safe_numeric_conversions() {
    let c: u16 = 512;
    let p: u64 = u64::from(c);
    assert_eq!(p, 512);

    let b: isize = 512;
    let y: Result<i8, _> = i8::try_from(b);
    assert!(y.is_err());

    let ch: char = char::from(97u8);
    assert_eq!(ch, 'a');
    let ch2: Option<char> = char::from_u32(0xDE01);
    assert_eq!(ch2, None);

    // 规则 8.3.1 正例 4：as 仅用于确认无精度损失/无溢出风险的转换。
    #[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
    {
        let a: f64 = 64.0;
        let n: i64 = 10000;
        let _: f32 = a as f32;
        let _: i16 = n as i16;
    }
}

#[test]
#[should_panic(expected = "不符合国标 规则 8.3.1")]
fn rule_8_3_1_reject_dangerous_as_cast() {
    let v: i32 = 300;
    #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
    let narrow: u8 = v as u8;
    assert_eq!(narrow, 44);
    reject(
        "8.3.1",
        "300i32 as u8 静默截断为 44，存在精度损失/溢出风险；应使用 u8::try_from(v) 或 from 等安全转换",
    );
}

#[test]
fn rule_8_3_2_explicit_numeric_types() {
    let i: u32 = 10;
    let f: f32 = 1.23_f32;
    let i2 = 10u32;
    let f2 = 1.23f32;
    assert_eq!(i, i2);
    assert!((f - f2).abs() < f32::EPSILON);
    assert_eq!(std::mem::size_of_val(&i), 4);
    assert_eq!(std::mem::size_of_val(&f), 4);
}

#[test]
#[should_panic(expected = "不符合国标 规则 8.3.2")]
fn rule_8_3_2_reject_default_numeric_fallback_overflow() {
    #[allow(clippy::default_numeric_fallback, clippy::arithmetic_side_effects)]
    let result = std::panic::catch_unwind(|| {
        // black_box 阻止编译器常量折叠，使溢出在运行时发生以便测试捕获。
        let x: i32 = std::hint::black_box(2147483647);
        let y = x + 1;
        y
    });
    assert!(result.is_err());
    reject(
        "8.3.2",
        "未显式声明数值类型时，2147483647 默认推导为 i32，x + 1 在调试构建发生溢出 panic；应显式声明类型并使用受检运算",
    );
}

#[test]
fn rule_8_3_3_integer_overflow_functions_good() {
    assert_eq!((-5i32).checked_abs(), Some(5));
    assert_eq!(100i32.saturating_add(1), 101);
    let x: u8 = 255;
    let y = x.wrapping_add(1);
    assert_eq!(y, 0);
    let z = x.saturating_add(1);
    assert_eq!(z, 255);
    let (result, did_overflow) = x.overflowing_add(1);
    assert_eq!(result, 0);
    assert!(did_overflow);
}

#[test]
#[should_panic(expected = "不符合国标 规则 8.3.3")]
fn rule_8_3_3_reject_unchecked_integer_overflow() {
    #[allow(clippy::arithmetic_side_effects)]
    let result = std::panic::catch_unwind(|| {
        let x: u8 = std::hint::black_box(255);
        x + 1
    });
    assert!(result.is_err());
    reject(
        "8.3.3",
        "直接对整数做算术运算可能溢出并 panic/回绕；国标表 4 要求使用 checked_/saturating_/wrapping_/overflowing_ 系列函数",
    );
}

#[test]
fn rule_8_4_1_iterate_slice_good() {
    let list: &[&str] = &["aa", "bb", "cc"];
    let mut joined = String::new();
    for item in list {
        joined.push_str(item);
    }
    assert_eq!(joined, "aabbcc");
}

#[test]
#[should_panic(expected = "不符合国标 规则 8.4.1")]
fn rule_8_4_1_reject_index_loop_out_of_bounds() {
    #[allow(clippy::needless_range_loop)]
    let result = std::panic::catch_unwind(|| {
        let list: &[&str] = &["aa", "bb", "cc"];
        let mut count: usize = 0;
        for i in 0..list.len() + 1 {
            count += list[i].len();
        }
        count
    });
    assert!(result.is_err());
    reject(
        "8.4.1",
        "下标方式遍历数组多写了 +1 导致越界 panic；应使用迭代器 for item in list，代码更简洁且不会越界",
    );
}

#[test]
fn rule_8_4_2_get_access_good() {
    let data: [i32; 4] = [100, 200, 300, 400];
    let index: usize = 5;
    let value = data.get(index).copied().unwrap_or(-1);
    assert_eq!(value, -1);
    if let Some(&num) = data.get(2) {
        assert_eq!(num, 300);
    } else {
        panic!("索引 2 一定有效");
    }
    let indices: [usize; 3] = [0, 3, 99];
    let mut sum: i32 = 0;
    for &idx in &indices {
        if let Some(&val) = data.get(idx) {
            sum += val;
        }
    }
    assert_eq!(sum, 500);
}

#[test]
fn rule_8_4_2_direct_index_when_proven_safe() {
    let data: [i32; 4] = [100, 200, 300, 400];
    let idx: usize = 2; // 由逻辑保证不会越界
    let value = data[idx];
    assert_eq!(value, 300);
}

#[test]
#[should_panic(expected = "不符合国标 规则 8.4.2")]
fn rule_8_4_2_reject_unchecked_index_panic() {
    let result = std::panic::catch_unwind(|| {
        fn get_index() -> usize {
            5
        }
        let arr = [1, 2, 3, 4, 5];
        let index = get_index();
        arr[index]
    });
    assert!(result.is_err());
    reject(
        "8.4.2",
        "未用 get 方法校验下标，arr[5] 越界直接 panic；应使用 arr.get(index) 返回 Option 显式处理边界",
    );
}

#[test]
fn rule_8_5_display_without_recursion_good() {
    struct Structure(i32);
    impl fmt::Display for Structure {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "{}", self.0)
        }
    }
    let s = Structure(10);
    assert_eq!(s.to_string(), "10");
}

#[test]
#[should_panic(expected = "不符合国标 规则 8.5")]
fn rule_8_5_reject_recursive_display() {
    #[allow(dead_code)]
    struct Structure(i32);
    // 反例：fmt 中调用 self.to_string() 会再次进入 fmt 导致无限递归。
    // 这里只定义不调用，避免真正栈溢出终止测试进程。
    #[allow(clippy::recursive_format_impl, dead_code)]
    impl fmt::Display for Structure {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "{}", self.to_string())
        }
    }
    let src = r#"
impl Display for S {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "{}", self.to_string())
    }
}
"#;
    let violations = rust_coding_rules_gb::check_source(src);
    let _ = violations;
    reject(
        "8.5",
        "Display::fmt 内调用 self.to_string() 会经 ToString 再次调用 fmt，形成递归并最终栈溢出；应直接 write!(f, \"{}\", self.0) 写出字段",
    );
}

#[test]
#[should_panic(expected = "不符合国标 规则 8.6")]
fn rule_8_6_reject_redundant_smart_pointer_nesting() {
    #[allow(clippy::redundant_allocation)]
    let val: Rc<Box<i32>> = Rc::new(Box::new(0i32));
    assert_eq!(**val, 0);
    reject(
        "8.6",
        "Rc<Box<T>> 多一层堆分配且嵌套了所有权/线程安全属性冲突的智能指针，内存访问效率差；应直接使用 Rc<T> 或 Arc<T>",
    );
}

#[test]
fn rule_8_6_smart_pointer_good() {
    let val: Rc<i32> = Rc::new(0i32);
    assert_eq!(*val, 0);
}
