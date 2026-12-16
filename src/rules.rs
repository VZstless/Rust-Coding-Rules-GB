//! 标准规则清单及其执行方式映射。
//! 版权：测试用例；功能：汇总 SJ/T Rust 编码规则；作者：Rust-Coding-Rules-GB；日期：2026-01-01

/// 一条国标编码规则及其对应的 fmt / clippy / 自定义 lint / 测试用例。
#[derive(Debug, Clone, Copy)]
pub struct Rule {
    /// 标准条款号。
    pub id: &'static str,
    /// 标准要求摘要。
    pub requirement: &'static str,
    /// 规则落地方式。
    pub enforcement: &'static str,
    /// 对应测试文件。
    pub test_file: &'static str,
}

/// 全部规则映射表。
#[must_use]
pub fn all_rules() -> &'static [Rule] {
    &[
        Rule {
            id: "6.1",
            requirement: "标识符命名清晰、英文、布尔使用肯定形式",
            enforcement: "rustc 命名 lint + gb::boolean-affirmative + disallowed-names",
            test_file: "tests/ch06_naming.rs",
        },
        Rule {
            id: "6.2",
            requirement: "按程序成分采用 snake_case / UpperCamelCase / UPPER_SNAKE_CASE，构造函数 new/with/from",
            enforcement: "rustc non_snake_case/non_camel_case_types/non_upper_case_globals + gb::constructor-prefix",
            test_file: "tests/ch06_naming.rs",
        },
        Rule {
            id: "6.3",
            requirement: "泛型参数 T/U/E/K/V/F/A/R/N/M 与生存期 'a/'b 命名",
            enforcement: "rustc 命名 lint + gb::generic-naming",
            test_file: "tests/ch06_naming.rs",
        },
        Rule {
            id: "6.4",
            requirement: "as_(借用->借用) / to_(借用->拥有或 Copy 拥有->拥有) / into_(拥有->拥有)",
            enforcement: "clippy::wrong_self_convention + gb::conversion-prefix",
            test_file: "tests/ch06_naming.rs",
        },
        Rule {
            id: "7.1",
            requirement: "行宽<=100、结构边界换行、运算符续行、空行分隔、空格缩进",
            enforcement: "rustfmt.toml + gb::no-tabs / gb::file-header-comment",
            test_file: "tests/ch07_format_comments.rs",
        },
        Rule {
            id: "7.2",
            requirement: "必要注释、同步维护、同语言同风格、unsafe 块写 // # Safety",
            enforcement: "clippy::undocumented_unsafe_blocks + gb::unsafe-block-comment",
            test_file: "tests/ch07_format_comments.rs",
        },
        Rule {
            id: "7.3",
            requirement: "外部 API 文档注释 # Safety / # Errors / # Panics",
            enforcement: "clippy::missing_safety_doc / missing_errors_doc / missing_panics_doc",
            test_file: "tests/ch07_format_comments.rs",
        },
        Rule {
            id: "7.4",
            requirement: "文件头注释宜含版权、功能、作者、日期、注意事项",
            enforcement: "gb::file-header-comment",
            test_file: "tests/ch07_format_comments.rs",
        },
        Rule {
            id: "8.1.1",
            requirement: "常量不应使用内部可变性类型",
            enforcement: "clippy::declare_interior_mutable_const + borrow_interior_mutable_const",
            test_file: "tests/ch08_data_types.rs",
        },
        Rule {
            id: "8.1.2",
            requirement: "优先使用标准库预定义数值常量",
            enforcement: "clippy::approx_constant + gb::predefined-numeric-constant",
            test_file: "tests/ch08_data_types.rs",
        },
        Rule {
            id: "8.2",
            requirement: "布尔条件直接判断，避免与 true/false 比较",
            enforcement: "clippy::bool_comparison + bool_assert_comparison",
            test_file: "tests/ch08_data_types.rs",
        },
        Rule {
            id: "8.3.1",
            requirement: "使用 from/try_from 等安全转换，慎用 as",
            enforcement: "clippy::cast_lossless/cast_possible_truncation/cast_possible_wrap/cast_sign_loss/cast_precision_loss/checked_conversions",
            test_file: "tests/ch08_data_types.rs",
        },
        Rule {
            id: "8.3.2",
            requirement: "数值型变量显式声明类型",
            enforcement: "clippy::default_numeric_fallback",
            test_file: "tests/ch08_data_types.rs",
        },
        Rule {
            id: "8.3.3",
            requirement: "整数运算使用 checked_/saturating_/wrapping_/overflowing_ 处理溢出",
            enforcement: "clippy::arithmetic_side_effects",
            test_file: "tests/ch08_data_types.rs",
        },
        Rule {
            id: "8.4.1",
            requirement: "遍历切片/数组宜使用迭代器",
            enforcement: "clippy::needless_range_loop",
            test_file: "tests/ch08_data_types.rs",
        },
        Rule {
            id: "8.4.2",
            requirement: "下标访问应使用 get 避免越界",
            enforcement: "clippy::indexing_slicing",
            test_file: "tests/ch08_data_types.rs",
        },
        Rule {
            id: "8.5",
            requirement: "实现格式化特型时避免递归调用",
            enforcement: "clippy::recursive_format_impl",
            test_file: "tests/ch08_data_types.rs",
        },
        Rule {
            id: "8.6",
            requirement: "不嵌套使用线程安全属性不同或所有权/内部可变性冲突的智能指针",
            enforcement: "clippy::redundant_allocation",
            test_file: "tests/ch08_data_types.rs",
        },
        Rule {
            id: "9.1",
            requirement: "判断与取值合并处理（let-else 等）",
            enforcement: "clippy::manual_let_else + unwrap_used",
            test_file: "tests/ch09_control_flow.rs",
        },
        Rule {
            id: "9.2",
            requirement: "循环和递归设置安全退出条件并推进状态",
            enforcement: "测试用例 + gb::loop-progress",
            test_file: "tests/ch09_control_flow.rs",
        },
        Rule {
            id: "9.3",
            requirement: "多层级运算符表达式使用括号明确顺序",
            enforcement: "clippy::precedence",
            test_file: "tests/ch09_control_flow.rs",
        },
        Rule {
            id: "10.1",
            requirement: "大内存变量不应按值传递",
            enforcement: "clippy::ptr_arg / large_types_passed_by_value / needless_pass_by_value",
            test_file: "tests/ch10_functions.rs",
        },
        Rule {
            id: "10.2",
            requirement: "成功失败语义使用 Result 承载",
            enforcement: "测试用例 + 人工评审",
            test_file: "tests/ch10_functions.rs",
        },
        Rule {
            id: "10.3",
            requirement: "Future/Iterator/返回关键信息的类型和函数添加 #[must_use]",
            enforcement: "rustc unused_must_use + clippy::must_use_candidate",
            test_file: "tests/ch10_functions.rs",
        },
        Rule {
            id: "10.4",
            requirement: "extern 必须指定 ABI 标识",
            enforcement: "rustc missing_abi + rustfmt force_explicit_abi",
            test_file: "tests/ch10_functions.rs",
        },
        Rule {
            id: "11.1",
            requirement: "相等性、排序、散列比较逻辑一致",
            enforcement: "clippy::derived_hash_with_manual_eq/derive_ord_xor_partial_ord/non_canonical_partial_ord_impl",
            test_file: "tests/ch11_generics_traits.rs",
        },
        Rule {
            id: "11.2",
            requirement: "特型单一职责",
            enforcement: "测试用例 + 人工评审",
            test_file: "tests/ch11_generics_traits.rs",
        },
        Rule {
            id: "11.3",
            requirement: "特型默认实现仅使用自身/超特型/标准库方法",
            enforcement: "gb::trait-default-external-dependency",
            test_file: "tests/ch11_generics_traits.rs",
        },
        Rule {
            id: "11.4",
            requirement: "仅为特型添加必要超特型",
            enforcement: "测试用例 + 人工评审",
            test_file: "tests/ch11_generics_traits.rs",
        },
        Rule {
            id: "11.5",
            requirement: "泛型仅添加必要特型约束",
            enforcement: "gb::unnecessary-trait-bound",
            test_file: "tests/ch11_generics_traits.rs",
        },
        Rule {
            id: "11.6",
            requirement: "类型转换优先实现 From，泛型限界优先 Into",
            enforcement: "clippy::from_over_into + gb::prefer-into-bound",
            test_file: "tests/ch11_generics_traits.rs",
        },
        Rule {
            id: "12",
            requirement: "Option/Result 显式处理，避免对可容错操作 unwrap",
            enforcement: "clippy::unwrap_used/expect_used/unwrap_in_result",
            test_file: "tests/ch12_errors.rs",
        },
        Rule {
            id: "13",
            requirement: "使用模块名前缀或别名导入，避免通配符 *",
            enforcement: "clippy::wildcard_imports/enum_glob_use",
            test_file: "tests/ch13_modules.rs",
        },
        Rule {
            id: "14.1",
            requirement: "过程宏私有标识符包裹在独立词法作用域",
            enforcement: "gb::proc-macro-hygiene + 过程宏测试",
            test_file: "tests/ch14_macros.rs",
        },
        Rule {
            id: "14.2",
            requirement: "声明宏按需显式与外界交互",
            enforcement: "测试用例（标识符片段说明符卫生性）",
            test_file: "tests/ch14_macros.rs",
        },
        Rule {
            id: "14.3",
            requirement: "宏中动态适配标识符作为参数传入，避免硬编码",
            enforcement: "gb::macro-hardcoded-identifier",
            test_file: "tests/ch14_macros.rs",
        },
        Rule {
            id: "14.4",
            requirement: "宏内引用标准库/外部库程序项使用绝对路径",
            enforcement: "gb::macro-absolute-path",
            test_file: "tests/ch14_macros.rs",
        },
        Rule {
            id: "14.5",
            requirement: "跨模块/跨块包宏使用 #[macro_export]",
            enforcement: "测试用例 + gb::macro-crate-path",
            test_file: "tests/ch14_macros.rs",
        },
        Rule {
            id: "14.6",
            requirement: "同块包宏调用使用 $crate::宏名，跨块包 use 导入",
            enforcement: "clippy::crate_in_macro_def + gb::macro-crate-path",
            test_file: "tests/ch14_macros.rs",
        },
        Rule {
            id: "15.1.1",
            requirement: "仅安全 Rust 无法满足需求时使用 unsafe",
            enforcement: "rustc unused_unsafe + gb::unnecessary-unsafe-fn",
            test_file: "tests/ch15_safety.rs",
        },
        Rule {
            id: "15.1.2",
            requirement: "尽量缩小 unsafe 代码块范围",
            enforcement: "clippy::multiple_unsafe_ops_per_block + gb::minimal-unsafe-block",
            test_file: "tests/ch15_safety.rs",
        },
        Rule {
            id: "15.1.3",
            requirement: "执行非安全操作且未符合前置条件的函数标记 unsafe",
            enforcement: "clippy::not_unsafe_ptr_arg_deref + missing_safety_doc",
            test_file: "tests/ch15_safety.rs",
        },
        Rule {
            id: "15.1.4",
            requirement: "裸指针解引用等非安全操作在 unsafe 块内执行",
            enforcement: "rustc unsafe_op_in_unsafe_fn + 语言级检查",
            test_file: "tests/ch15_safety.rs",
        },
        Rule {
            id: "15.1.5",
            requirement: "不应为避开编译器检查而引入 unsafe",
            enforcement: "测试用例 + 人工评审",
            test_file: "tests/ch15_safety.rs",
        },
        Rule {
            id: "15.1.6",
            requirement: "不通过 unsafe 将不可变借用/指针转为可变借用",
            enforcement: "clippy::mut_from_ref + rustc invalid_reference_casting",
            test_file: "tests/ch15_safety.rs",
        },
        Rule {
            id: "15.1.7",
            requirement: "不通过宏将 unsafe 伪装为 safe",
            enforcement: "clippy::macro_metavars_in_unsafe + gb::macro-hides-unsafe",
            test_file: "tests/ch15_safety.rs",
        },
        Rule {
            id: "15.2.1",
            requirement: "FFI 边界内存由创建者释放",
            enforcement: "测试用例 + 人工评审",
            test_file: "tests/ch15_safety.rs",
        },
        Rule {
            id: "15.2.2",
            requirement: "FFI 返回值使用前检查空指针/错误码",
            enforcement: "测试用例 + 人工评审",
            test_file: "tests/ch15_safety.rs",
        },
        Rule {
            id: "15.2.3",
            requirement: "外部资源管理宜使用 RAII",
            enforcement: "测试用例 + 人工评审",
            test_file: "tests/ch15_safety.rs",
        },
        Rule {
            id: "15.2.4",
            requirement: "FFI 边界使用 C 兼容字符串类型",
            enforcement: "gb::c-string-ffi",
            test_file: "tests/ch15_safety.rs",
        },
        Rule {
            id: "15.2.5",
            requirement: "FFI 跨边界数据保持内存布局兼容（#[repr(C)]）",
            enforcement: "rustc improper_ctypes/improper_ctypes_definitions + 测试用例",
            test_file: "tests/ch15_safety.rs",
        },
        Rule {
            id: "15.2.6",
            requirement: "C 不可重入函数替换为可重入函数或 Rust 安全替代",
            enforcement: "clippy::disallowed_methods（localtime 等）",
            test_file: "tests/ch15_safety.rs",
        },
        Rule {
            id: "15.2.7",
            requirement: "FFI 缓冲区操作使用 Rust 函数或提前边界校验",
            enforcement: "clippy::disallowed_methods（strcat/strcpy/sprintf）+ clippy::manual_memcpy",
            test_file: "tests/ch15_safety.rs",
        },
        Rule {
            id: "15.3.1",
            requirement: "可变静态全局变量应使用共享数据结构（原子类型）",
            enforcement: "rustc static_mut_refs + gb::no-static-mut",
            test_file: "tests/ch15_safety.rs",
        },
        Rule {
            id: "15.3.2",
            requirement: "不为非线程安全类型实现 Sync/Send",
            enforcement: "clippy::non_send_fields_in_send_ty + arc_with_non_send_sync + gb::unsafe-sync-send",
            test_file: "tests/ch15_safety.rs",
        },
        Rule {
            id: "15.3.3",
            requirement: "异步调度使用非阻塞函数",
            enforcement: "clippy::disallowed_methods（std::thread::sleep）",
            test_file: "tests/ch15_safety.rs",
        },
        Rule {
            id: "15.3.4",
            requirement: "共享标量类型使用对应原子类型",
            enforcement: "clippy::mutex_atomic/mutex_integer",
            test_file: "tests/ch15_safety.rs",
        },
        Rule {
            id: "15.4.1",
            requirement: "校验内存申请输入参数和返回值",
            enforcement: "测试用例 + 人工评审",
            test_file: "tests/ch15_safety.rs",
        },
        Rule {
            id: "15.4.2",
            requirement: "使用指针/地址时确认内存数据有效",
            enforcement: "rustc dangling_pointers_from_locals + 测试用例",
            test_file: "tests/ch15_safety.rs",
        },
        Rule {
            id: "15.4.3",
            requirement: "使用 RAII 模式释放内存",
            enforcement: "测试用例 + 人工评审",
            test_file: "tests/ch15_safety.rs",
        },
        Rule {
            id: "15.4.4",
            requirement: "敏感数据使用 Rust 专用函数（write_volatile）清理",
            enforcement: "gb::volatile-zero",
            test_file: "tests/ch15_safety.rs",
        },
    ]
}
