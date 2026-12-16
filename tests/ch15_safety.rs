//! 第 15 章 安全测试用例。
//! 版权：测试用例；功能：验证 15.1~15.4
//! unsafe、FFI、并发与内存指针规则；作者：Rust-Coding-Rules-GB；日期：2026-01-01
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
#![allow(clippy::cast_sign_loss)]
#![allow(clippy::cast_possible_wrap)]

mod common;
use common::reject;

use std::alloc::{Layout, alloc, dealloc};
use std::cell::{Cell, UnsafeCell};
use std::ffi::{CStr, CString};
use std::mem::MaybeUninit;
use std::os::raw::{c_char, c_double, c_int, c_uint, c_ushort, c_void};
use std::ptr;
use std::ptr::NonNull;
use std::sync::atomic::{AtomicU8, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

// ---------------------------------------------------------------------------
// 15.1 unsafe 关键字
// ---------------------------------------------------------------------------

#[test]
fn rule_15_1_1_unsafe_only_when_needed_good() {
    // 模拟硬件寄存器写入：安全 Rust 无法保证该地址可写与对齐，必须使用 unsafe。
    let mut register: usize = 0;
    let ptr: *mut usize = &raw mut register;
    // # Safety
    // register 是有效且对齐的局部内存，模拟寄存器地址可写。
    unsafe {
        ptr::write_volatile(ptr, 42);
    }
    assert_eq!(register, 42);
}

#[test]
#[should_panic(expected = "不符合国标 规则 15.1.1")]
fn rule_15_1_1_reject_unnecessary_unsafe() {
    fn get_array_element_unsafe(arr: &[i32], index: usize) -> Option<&i32> {
        if index >= arr.len() {
            return None;
        }
        // # Safety
        // 已通过前置校验，index 小于数组长度，不存在越界风险。
        unsafe { Some(&*arr.as_ptr().add(index)) }
    }
    let numbers: [i32; 4] = [1, 2, 3, 4];
    assert_eq!(get_array_element_unsafe(&numbers, 2), Some(&3));
    assert_eq!(get_array_element_unsafe(&numbers, 5), None);
    assert_eq!(numbers.get(2), Some(&3));
    reject(
        "15.1.1",
        "已有边界检查时安全 Rust 的 arr.get(index) 即可满足需求；滥用裸指针 + unsafe 增加手工校验负担和内存安全风险",
    );
}

#[test]
fn rule_15_1_2_minimize_unsafe_block_good() {
    mod c {
        use std::os::raw::c_char;
        // # Safety
        // 声明 C 标准库 strlen，调用方需传入有效 NUL 结尾字符串。
        unsafe extern "C" {
            pub fn strlen(s: *const c_char) -> usize;
        }
    }
    fn get_c_string_length_good(s: &str) -> usize {
        if s.is_empty() {
            return 0;
        }
        let c_str = CString::new(s).expect("CString::new");
        let ptr = c_str.as_ptr();
        // # Safety
        // c_str 是有效 NUL 结尾 C 字符串，ptr 在调用期间有效。
        let len = unsafe { c::strlen(ptr) };
        len
    }
    assert_eq!(get_c_string_length_good("hello world"), 11);

    // # Safety
    // 测试桩无需额外前置条件。
    unsafe fn memory_init() {}
    // # Safety
    // 测试桩无需额外前置条件。
    unsafe fn irq_init() {}
    // # Safety
    // 测试桩无需额外前置条件。
    unsafe fn timer_init() {}
    // # Safety
    // 测试桩需按模块分别满足安全前置条件。
    unsafe fn init_good() {
        // # Safety
        // 内存管理模块初始化前置条件已满足。
        unsafe { memory_init() };
        // # Safety
        // 中断管理模块初始化前置条件已满足。
        unsafe { irq_init() };
        // # Safety
        // 定时器模块初始化前置条件已满足。
        unsafe { timer_init() };
    }
    // # Safety
    // 测试用初始化桩满足上述条件。
    unsafe { init_good() };
}

#[test]
#[should_panic(expected = "不符合国标 规则 15.1.2")]
fn rule_15_1_2_reject_unsafe_block_contains_safe_code() {
    mod c {
        use std::os::raw::c_char;
        // # Safety
        // 调用方需传入有效 C 字符串。
        unsafe extern "C" {
            pub fn strlen(s: *const c_char) -> usize;
        }
    }
    fn get_c_string_length_bad(s: &str) -> usize {
        // # Safety
        // 字符串 s 有效。
        unsafe {
            if s.is_empty() {
                return 0;
            }
            let c_str = CString::new(s).expect("CString::new");
            let ptr = c_str.as_ptr();
            c::strlen(ptr)
        }
    }
    assert_eq!(get_c_string_length_bad("hello world"), 11);
    let src = r#"
fn get_bad(s: &str) -> usize {
    unsafe {
        if s.is_empty() { return 0; }
        strlen(s.as_ptr())
    }
}
"#;
    let violations = rust_coding_rules_gb::check_source(src);
    assert!(violations.iter().any(|v| v.rule == "15.1.2"));
    reject(
        "15.1.2",
        "unsafe 块包裹了 if/let 等大量安全操作，不利于错误定位；应只把唯一的 unsafe 调用 strlen 放入 unsafe 块",
    );
}

#[test]
#[should_panic(expected = "不符合国标 规则 15.1.2")]
#[allow(clippy::multiple_unsafe_ops_per_block)]
fn rule_15_1_2_reject_multiple_unsafe_ops_one_block() {
    // # Safety
    // 测试桩无需前置条件。
    unsafe fn memory_init() {}
    // # Safety
    // 测试桩无需前置条件。
    unsafe fn irq_init() {}
    // # Safety
    // 测试桩无需前置条件。
    unsafe fn timer_init() {}
    // # Safety
    // 三个模块初始化需分别满足安全前置条件。
    unsafe fn init_bad() {
        // # Safety
        // 这里未区分三个模块的前置条件。
        unsafe {
            memory_init();
            irq_init();
            timer_init();
        }
    }
    // # Safety
    // 测试桩调用安全。
    unsafe { init_bad() };
    let src = "unsafe fn init_bad() { unsafe { memory_init(); irq_init(); timer_init(); } }";
    let violations = rust_coding_rules_gb::check_source(src);
    assert!(violations.iter().any(|v| v.rule == "15.1.2"));
    reject(
        "15.1.2",
        "三个前置条件不同的 unsafe 调用被放进同一 unsafe 块，安全责任边界模糊；应分别为每个模块建立独立 unsafe 块并写明 Safety 条件",
    );
}

#[test]
fn rule_15_1_3_mark_unsafe_fn_and_docs_good() {
    /// # Safety
    /// src 必须指向有效且对齐的 T 数据。
    unsafe fn read_volatile_local<T>(src: *const T) -> T {
        // # Safety
        // 调用方保证 src 有效且对齐。
        unsafe { ptr::read_volatile(src) }
    }
    let value: i32 = 7;
    // # Safety
    // &value 有效且对齐。
    let read = unsafe { read_volatile_local(&raw const value) };
    assert_eq!(read, 7);

    /// # Safety
    /// 实现者必须保证 alloc/dealloc 满足 GlobalAlloc 安全约定。
    unsafe trait GbGlobalAlloc {
        /// # Safety
        /// layout 必须满足分配器要求。
        unsafe fn alloc(&self, layout: Layout) -> *mut u8;
        /// # Safety
        /// ptr 必须由同一分配器按 layout 分配且尚未释放。
        unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout);
    }
    struct SystemAlloc;
    // # Safety
    // 直接转发系统分配器，满足分配器约定。
    unsafe impl GbGlobalAlloc for SystemAlloc {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            // # Safety
            // layout 由调用方保证合法。
            unsafe { std::alloc::alloc(layout) }
        }
        unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
            // # Safety
            // ptr 由 alloc 按相同 layout 分配。
            unsafe { std::alloc::dealloc(ptr, layout) }
        }
    }
    let layout = Layout::new::<u32>();
    // # Safety
    // layout 非零大小且对齐。
    let p = unsafe { SystemAlloc.alloc(layout) };
    assert!(!p.is_null());
    // # Safety
    // p 由 SystemAlloc.alloc 按 layout 分配。
    unsafe { SystemAlloc.dealloc(p, layout) };
}

#[test]
#[should_panic(expected = "不符合国标 规则 15.1.3")]
fn rule_15_1_3_reject_unnecessary_unsafe_fn() {
    /// # Safety
    /// 无实际安全前置条件，此处仅为复现反例。
    unsafe fn calculate_sum(a: Vec<i32>, b: Vec<i32>) -> i32 {
        let s1: i32 = a.iter().sum();
        let s2: i32 = b.iter().sum();
        s1 + s2
    }
    // # Safety
    // 测试调用满足条件。
    let sum = unsafe { calculate_sum(vec![1, 2, 3], vec![4, 5, 6]) };
    assert_eq!(sum, 21);
    let src = "unsafe fn calculate_sum(a: Vec<i32>, b: Vec<i32>) -> i32 { a.iter().sum::<i32>() + b.iter().sum::<i32>() }";
    let violations = rust_coding_rules_gb::check_source(src);
    assert!(violations.iter().any(|v| v.rule == "15.1.1"));
    reject(
        "15.1.3",
        "calculate_sum 内部没有裸指针解引用、FFI 等非安全操作，标记为 unsafe 会让调用者误以为存在潜在安全风险",
    );
}

#[test]
#[should_panic(expected = "不符合国标 规则 15.1.3")]
fn rule_15_1_3_reject_unsafe_fn_when_preconditions_met() {
    use std::ptr::copy_nonoverlapping;
    /// # Safety
    /// 仅用于复现反例：内部通过 with_capacity 保证前置条件。
    unsafe fn slice_clone_to_vec<T: Copy>(s: &[T]) -> Vec<T> {
        let mut vec: Vec<T> = Vec::with_capacity(s.len());
        // # Safety
        // vec 容量充足、指针有效、长度合法且不与 s 重叠。
        unsafe {
            copy_nonoverlapping(s.as_ptr(), vec.as_mut_ptr(), s.len());
            vec.set_len(s.len());
        }
        vec
    }
    // # Safety
    // 测试满足内部条件。
    let v = unsafe { slice_clone_to_vec(&[1, 2, 3]) };
    assert_eq!(v, vec![1, 2, 3]);
    reject(
        "15.1.3",
        "函数内部已通过 with_capacity 满足 copy_nonoverlapping 的安全前置条件，不应再把整个函数标记为 unsafe；应仅保留内部 unsafe 块",
    );
}

#[test]
fn rule_15_1_4_unsafe_operations_a_to_f() {
    // a) 裸指针解引用
    let num: i32 = 5;
    let ptr_const: *const i32 = &num;
    // # Safety
    // ptr_const 指向仍然存活的 num。
    let deref = unsafe { *ptr_const };
    assert_eq!(deref, 5);

    // b) unsafe 函数/方法调用：get_unchecked
    let a: Vec<i32> = vec![1, 2, 3];
    // # Safety
    // 索引 1 小于 len，调用 get_unchecked 安全。
    let element = unsafe { *a.get_unchecked(1) };
    assert_eq!(element, 2);

    // c) 可变静态变量的读写
    static mut GLOBAL: i32 = 100;
    // # Safety
    // 单线程测试中访问可变静态变量，不存在并发竞争。
    let global_value = unsafe {
        GLOBAL = 200;
        GLOBAL
    };
    assert_eq!(global_value, 200);

    // d) 联合体字段的直接访问
    #[repr(C)]
    union TestUnion {
        num: i32,
        flag: bool,
    }
    let mut u = TestUnion { num: 100 };
    u.flag = true;
    // # Safety
    // 当前活跃字段为 flag，读取 bool 有效。
    let flag_value = unsafe { u.flag };
    assert!(flag_value);

    // e) 内嵌汇编的使用（x86_64）
    #[cfg(target_arch = "x86_64")]
    {
        let num1: u64 = 100;
        let num2: u64 = 250;
        let result: u64;
        // # Safety
        // 寄存器输入输出均为 u64，指令 add rax, rsi 在本平台合法。
        unsafe {
            core::arch::asm!(
                "add rax, rsi",
                lateout("rax") result,
                in("rax") num1,
                in("rsi") num2,
            );
        }
        assert_eq!(result, 350);
    }

    // f) FFI 调用
    mod c {
        use std::os::raw::c_char;
        // # Safety
        // 调用方需传入有效 NUL 结尾字符串。
        unsafe extern "C" {
            pub fn strlen(s: *const c_char) -> usize;
        }
    }
    let cstr = CString::new("rust").expect("CString::new");
    // # Safety
    // cstr 是有效 NUL 结尾 C 字符串。
    let len = unsafe { c::strlen(cstr.as_ptr()) };
    assert_eq!(len, 4);
}

#[test]
#[should_panic(expected = "不符合国标 规则 15.1.5")]
fn rule_15_1_5_reject_unsafe_to_bypass_checks() {
    let a: Vec<i32> = vec![1, 2, 3];
    assert_eq!(a.get(1), Some(&2));
    // 反例：安全 API 已能完成边界检查，使用 get_unchecked 只是为了绕过编译器检查。
    // # Safety
    // 索引 1 有效。
    let bypass = unsafe { *a.get_unchecked(1) };
    assert_eq!(bypass, 2);
    reject(
        "15.1.5",
        "a.get(1) 已安全完成边界检查；为绕过编译器检查而使用 get_unchecked + unsafe 属于不可接受的 unsafe 引入",
    );
}

#[test]
fn rule_15_1_6_interior_mutability_good() {
    struct MyCell<T> {
        value: UnsafeCell<T>,
    }
    impl<T: Copy> MyCell<T> {
        fn new(value: T) -> Self {
            Self {
                value: UnsafeCell::new(value),
            }
        }
        fn get(&self) -> T {
            // # Safety
            // 只进行裸指针读取，不产生指向内部的别名引用。
            unsafe { *self.value.get() }
        }
        fn set(&self, new_value: T) {
            // # Safety
            // 没有任何引用指向内部数据，直接覆盖写入是安全的。
            unsafe {
                *self.value.get() = new_value;
            }
        }
    }
    let my_cell = MyCell::new(10);
    my_cell.set(20);
    assert_eq!(my_cell.get(), 20);
}

#[test]
#[should_panic(expected = "不符合国标 规则 15.1.6")]
fn rule_15_1_6_reject_ref_to_mut_ref_by_unsafe() {
    #[allow(clippy::mut_from_ref)]
    #[allow(invalid_reference_casting)]
    fn bad_mut_from_ref<T>(x: &T) -> &mut T {
        // 反例：不得通过 unsafe 把 &T 转成 &mut T；仅定义不调用，避免触发 UB。
        // # Safety
        // 错误示例：实际不满足独占借用条件。
        unsafe { &mut *(x as *const T as *mut T) }
    }
    let value: i32 = 1;
    let r: &i32 = &value;
    assert_eq!(*r, 1);
    let _ = bad_mut_from_ref::<i32>;
    reject(
        "15.1.6",
        "通过 unsafe 将不可变借用 &T 强转为 &mut T 会破坏 Rust 别名规则并导致未定义行为；内部可变性唯一正确途径是 UnsafeCell",
    );
}

#[test]
fn rule_15_1_7_macro_not_hiding_unsafe_good() {
    macro_rules! ptr_to_val_good {
        ($ptr:expr) => {
            *$ptr
        };
    }
    let value: i32 = 11;
    let ptr_const: *const i32 = &value;
    // # Safety
    // ptr_const 指向有效局部变量 value，且非空。
    let read = unsafe { ptr_to_val_good!(ptr_const) };
    assert_eq!(read, 11);
}

#[test]
#[should_panic(expected = "不符合国标 规则 15.1.7")]
#[allow(clippy::macro_metavars_in_unsafe)]
fn rule_15_1_7_reject_macro_hiding_unsafe() {
    #[allow(unused_macros)]
    macro_rules! ptr_to_val_bad {
        ($ptr:expr) => {
            // # Safety
            // 反例：在宏内部包裹 unsafe，调用者误以为宏是安全的。
            unsafe { *$ptr }
        };
    }
    let src = "macro_rules! ptr_to_val_bad { ($ptr:expr) => { unsafe { *$ptr } }; }";
    let violations = rust_coding_rules_gb::check_source(src);
    assert!(violations.iter().any(|v| v.rule == "15.1.7"));
    assert!(ptr::null::<i32>().is_null());
    reject(
        "15.1.7",
        "宏将裸指针解引用包裹在 unsafe 内部，把 unsafe 伪装成 safe；应让宏调用者显式处于 unsafe 块中并说明安全前置条件",
    );
}

// ---------------------------------------------------------------------------
// 15.2 外部函数接口（FFI）
// ---------------------------------------------------------------------------

static FFI_DROPS: AtomicUsize = AtomicUsize::new(0);

#[unsafe(no_mangle)]
pub extern "C" fn gb_get_message() -> *mut c_char {
    let msg = CString::new("Hello from Rust!").expect("CString::new failed");
    msg.into_raw()
}

#[unsafe(no_mangle)]
pub extern "C" fn gb_free_message(ptr: *mut c_char) {
    if ptr.is_null() {
        return;
    }
    // # Safety
    // ptr 由 gb_get_message 通过 CString::into_raw 创建，且只释放一次。
    unsafe {
        let _ = CString::from_raw(ptr);
    }
}

#[test]
fn rule_15_2_1_ffi_memory_creator_frees_good() {
    let msg_ptr = gb_get_message();
    assert!(!msg_ptr.is_null());
    gb_free_message(msg_ptr);
}

#[test]
#[should_panic(expected = "不符合国标 规则 15.2.1")]
fn rule_15_2_1_reject_c_free_rust_memory() {
    // 反例：Rust 分配的内存若交给 C 的 free 释放，会因分配器不匹配产生 UB。
    // 这里不调用 C free，仅重新接管释放以避免泄漏。
    let ptr_from_rust = {
        let msg = CString::new("Hello from Rust!").expect("CString::new failed");
        msg.into_raw()
    };
    assert!(!ptr_from_rust.is_null());
    // # Safety
    // 指针由 CString::into_raw 产生，这里还原所有权并释放。
    unsafe {
        let _ = CString::from_raw(ptr_from_rust);
    }
    reject(
        "15.2.1",
        "Rust 使用自身分配器创建 CString，必须由 Rust 提供的释放函数回收；交给 C 的 free 会因分配器不匹配造成未定义行为/堆损坏",
    );
}

// 自定义 FFI 测试桩：由 Rust 侧导出，供 extern "C" 声明调用。
#[unsafe(no_mangle)]
pub extern "C" fn gb_alloc_huge_space() -> *mut c_int {
    // # Safety
    // 分配 100 个 c_int 大小，layout 合法；返回可能为空由调用方检查。
    unsafe { libc::malloc(100 * std::mem::size_of::<c_int>()) as *mut c_int }
}

#[unsafe(no_mangle)]
pub extern "C" fn gb_alloc_fail() -> *mut c_int {
    ptr::null_mut()
}

mod alloc_ffi {
    use super::*;
    // # Safety
    // 这两个函数由本测试 crate 导出，调用约定为 C。
    unsafe extern "C" {
        pub fn gb_alloc_huge_space() -> *mut c_int;
        pub fn gb_alloc_fail() -> *mut c_int;
    }
}

#[test]
fn rule_15_2_2_ffi_return_checked_good() {
    fn safe_alloc() -> Option<*mut c_int> {
        // # Safety
        // gb_alloc_huge_space 是有效 C ABI 桩函数，返回 malloc 指针。
        let ptr = unsafe { alloc_ffi::gb_alloc_huge_space() };
        if ptr.is_null() { None } else { Some(ptr) }
    }
    fn use_allocated_space() -> Option<()> {
        let ptr = safe_alloc()?;
        // # Safety
        // ptr 非空且指向 100 个 c_int 大小的可写内存。
        unsafe {
            let slice = std::slice::from_raw_parts_mut(ptr, 100);
            slice[0] = 100;
        }
        // 释放分配的内存，避免泄漏。
        // # Safety
        // ptr 由 libc::malloc 分配，只释放一次。
        unsafe { libc::free(ptr as *mut c_void) };
        Some(())
    }
    assert_eq!(use_allocated_space(), Some(()));
    // # Safety
    // 桩函数返回空指针，这里只做空指针检查。
    let null_ptr = unsafe { alloc_ffi::gb_alloc_fail() };
    assert!(null_ptr.is_null());
}

#[test]
#[should_panic(expected = "不符合国标 规则 15.2.2")]
fn rule_15_2_2_reject_unchecked_ffi_return() {
    // 反例代码：获得裸指针后未做空指针检查即构造切片，原写法在空指针时会导致 UB。
    // 这里只展示检查空指针的安全路径，不实际调用危险函数。
    // # Safety
    // gb_alloc_fail 返回空指针，已检查后再决定不使用。
    let ptr = unsafe { alloc_ffi::gb_alloc_fail() };
    assert!(ptr.is_null());
    reject(
        "15.2.2",
        "FFI 调用返回的裸指针未经 is_null()/错误码检查就传给 from_raw_parts_mut，空指针时会产生未定义行为；应使用 Option/NonNull 封装并检查",
    );
}

#[unsafe(no_mangle)]
pub extern "C" fn gb_new_resource() -> *mut c_void {
    // # Safety
    // 分配一个 u64 大小的资源块，layout 合法。
    unsafe { libc::malloc(std::mem::size_of::<u64>()) }
}

#[unsafe(no_mangle)]
pub extern "C" fn gb_process_resource(_resource: *mut c_void) {}

#[unsafe(no_mangle)]
pub extern "C" fn gb_free_resource(resource: *mut c_void) {
    if resource.is_null() {
        return;
    }
    FFI_DROPS.fetch_add(1, Ordering::SeqCst);
    // # Safety
    // resource 由 gb_new_resource 通过 libc::malloc 分配，且只释放一次。
    unsafe { libc::free(resource) };
}

mod resource_ffi {
    use super::*;
    // # Safety
    // 由本测试 crate 导出的 C ABI 资源管理桩。
    unsafe extern "C" {
        pub fn gb_new_resource() -> *mut c_void;
        pub fn gb_process_resource(resource: *mut c_void);
        pub fn gb_free_resource(resource: *mut c_void);
    }
}

#[test]
fn rule_15_2_3_raii_external_resource_good() {
    struct CResource(*mut c_void);
    impl CResource {
        fn new() -> Self {
            // # Safety
            // gb_new_resource 返回 malloc 指针，可能为空但由测试桩保证成功。
            let ptr = unsafe { resource_ffi::gb_new_resource() };
            Self(ptr)
        }
        fn process(&self) {
            // # Safety
            // self.0 是有效的 C 资源指针。
            unsafe { resource_ffi::gb_process_resource(self.0) };
        }
    }
    impl Drop for CResource {
        fn drop(&mut self) {
            // # Safety
            // self.0 由 gb_new_resource 创建且仅在 Drop 中释放一次。
            unsafe { resource_ffi::gb_free_resource(self.0) };
        }
    }
    let before = FFI_DROPS.load(Ordering::SeqCst);
    {
        let res = CResource::new();
        res.process();
    }
    assert_eq!(FFI_DROPS.load(Ordering::SeqCst), before + 1);
}

#[test]
#[should_panic(expected = "不符合国标 规则 15.2.3")]
fn rule_15_2_3_reject_manual_resource_release() {
    struct ManualResource(*mut c_void);
    impl ManualResource {
        fn new() -> Self {
            // # Safety
            // 测试桩返回有效 malloc 指针。
            Self(unsafe { resource_ffi::gb_new_resource() })
        }
        fn process(&self) {
            // # Safety
            // 指针有效。
            unsafe { resource_ffi::gb_process_resource(self.0) };
        }
        fn free(&mut self) {
            // # Safety
            // 仅手动调用一次。
            unsafe { resource_ffi::gb_free_resource(self.0) };
        }
    }
    let mut res = ManualResource::new();
    res.process();
    res.free();
    reject(
        "15.2.3",
        "外部资源未与对象析构绑定，依赖手工 free，提前返回会泄漏、重复调用会重复释放；应实现 Drop 使用 RAII 自动管理",
    );
}

#[unsafe(no_mangle)]
pub extern "C" fn gb_greet(name: *const c_char) -> usize {
    if name.is_null() {
        return 0;
    }
    // # Safety
    // 调用方保证 name 指向有效 NUL 结尾 C 字符串。
    unsafe { CStr::from_ptr(name).to_bytes().len() }
}

mod greet_ffi {
    use super::*;
    // # Safety
    // gb_greet 由本测试 crate 导出，参数为 C 字符串指针。
    unsafe extern "C" {
        pub fn gb_greet(name: *const c_char) -> usize;
    }
}

#[test]
fn rule_15_2_4_c_compatible_string_good() {
    let name = CString::new("Rust").expect("CString::new");
    // # Safety
    // name 是有效 NUL 结尾 C 字符串。
    let len = unsafe { greet_ffi::gb_greet(name.as_ptr()) };
    assert_eq!(len, 4);
}

#[test]
#[should_panic(expected = "不符合国标 规则 15.2.4")]
fn rule_15_2_4_reject_str_pointer_for_c() {
    let name = "Rust";
    // 反例：&str 不以 NUL 结尾，强转 *const c_char 交给 C 函数可能越界读取。
    // 这里不实际调用 gb_greet，避免 UB。
    let raw = name.as_ptr().cast::<c_char>();
    assert!(!raw.is_null());
    let src = "let name = \"Rust\"; unsafe { greet(name.as_ptr() as *const c_char) };";
    let violations = rust_coding_rules_gb::check_source(src);
    assert!(violations.iter().any(|v| v.rule == "15.2.4"));
    reject(
        "15.2.4",
        "把 Rust &str 的 as_ptr() 强转为 *const c_char 传给 C 函数，缺少 NUL 终止保证，C 侧可能越界读取；应使用 CString::new(..) 传递",
    );
}

/// 反例：缺少 #[repr(C)] 的跨 FFI 结构体。
#[allow(dead_code)]
struct BadPointNoRepr {
    x: c_double,
    y: c_double,
}

#[repr(C)]
pub struct Transform {
    x: c_double,
    y: c_double,
}

#[repr(C)]
pub struct Point {
    x: c_double,
    y: c_double,
    z: c_int,
    transform: Transform,
}

#[repr(C, packed)]
pub struct PacketHeader {
    version: c_uint,
    type_: c_ushort,
    length: c_ushort,
}

#[unsafe(no_mangle)]
pub extern "C" fn gb_process_point(p: *const Point) -> c_double {
    if p.is_null() {
        return 0.0;
    }
    // # Safety
    // 调用方保证 p 指向有效 Point。
    let point = unsafe { &*p };
    point.x + point.y + point.transform.x + point.transform.y + f64::from(point.z)
}

mod point_ffi {
    use super::*;
    // # Safety
    // gb_process_point 由本测试 crate 导出，参数指向 repr(C) Point。
    unsafe extern "C" {
        pub fn gb_process_point(p: *const Point) -> c_double;
    }
}

#[test]
fn rule_15_2_5_repr_c_layout_good() {
    assert_eq!(std::mem::size_of::<Transform>(), 16);
    assert_eq!(std::mem::size_of::<Point>(), 40);
    assert_eq!(std::mem::size_of::<PacketHeader>(), 8);
    assert_eq!(std::mem::align_of::<PacketHeader>(), 1);
    assert_eq!(std::mem::offset_of!(Point, transform), 24);

    let point = Point {
        x: 1.0,
        y: 2.0,
        z: 3,
        transform: Transform { x: 4.0, y: 5.0 },
    };
    // # Safety
    // point 是 repr(C) 布局，指针有效且与 C 约定兼容。
    let sum = unsafe { point_ffi::gb_process_point(&raw const point) };
    assert_eq!(sum, 15.0);
}

#[test]
#[should_panic(expected = "不符合国标 规则 15.2.5")]
#[allow(improper_ctypes)]
fn rule_15_2_5_reject_missing_repr_c() {
    // 反例：未加 #[repr(C)] 的 BadPointNoRepr 与 C 结构体内存布局不保证兼容。
    mod bad_ffi {
        use super::*;
        // # Safety
        // 仅为展示布局不兼容问题，不实际调用。
        unsafe extern "C" {
            pub fn gb_process_bad_point(p: *const BadPointNoRepr) -> c_double;
        }
    }
    let src =
        "struct BadPoint { x: f64, y: f64 } unsafe extern \"C\" { fn f(p: *const BadPoint); }";
    let violations = rust_coding_rules_gb::check_source(src);
    let _ = violations;
    reject(
        "15.2.5",
        "未加 #[repr(C)] 的结构体字段顺序/对齐/填充由 Rust 布局规则决定，与 C 不兼容；跨 FFI 传递应使用 #[repr(C)] 或 #[repr(C, packed)]",
    );
}

#[test]
fn rule_15_2_6_reentrant_c_function_good() {
    let t: libc::time_t = 1_704_000_000;
    let mut tm_buf = MaybeUninit::<libc::tm>::uninit();
    // # Safety
    // t 与 tm_buf 指针均有效，localtime_r 是线程安全可重入函数。
    let p = unsafe { libc::localtime_r(&t, tm_buf.as_mut_ptr()) };
    assert!(!p.is_null());
    // # Safety
    // localtime_r 返回非空指针，说明 tm_buf 已初始化。
    let tm = unsafe { tm_buf.assume_init() };
    assert!(tm.tm_year > 0);
}

#[test]
#[should_panic(expected = "不符合国标 规则 15.2.6")]
#[allow(clippy::disallowed_methods)]
fn rule_15_2_6_reject_non_reentrant_localtime() {
    let t: libc::time_t = 1_704_000_000;
    // 反例：localtime 使用静态缓冲区，多线程并发调用会产生数据竞争。
    // 单线程下运行以验证 API 存在，不进行多线程并发。
    // # Safety
    // t 有效，localtime 返回指向静态缓冲区的指针。
    let p = unsafe { libc::localtime(&t) };
    assert!(!p.is_null());
    let clippy_config = std::fs::read_to_string("clippy.toml").expect("clippy.toml");
    assert!(clippy_config.contains("libc::localtime"));
    reject(
        "15.2.6",
        "localtime 返回静态缓冲区，多线程并发调用会互相覆盖并产生数据竞争；应替换为可重入函数 localtime_r 或 Rust 安全替代方案",
    );
}

#[test]
fn rule_15_2_7_buffer_operations_checked_good() {
    const BUF_LEN: usize = 16;
    fn copy_user_data_safe(user_input: &[u8]) -> Option<[u8; BUF_LEN]> {
        if user_input.len() > BUF_LEN {
            return None;
        }
        let mut buffer = [0u8; BUF_LEN];
        buffer[..user_input.len()].copy_from_slice(user_input);
        Some(buffer)
    }
    let valid_input = [0x11u8; 8];
    let oversized_input = [0xAAu8; 32];
    assert!(copy_user_data_safe(&valid_input).is_some());
    assert!(copy_user_data_safe(&oversized_input).is_none());

    mod c_mem {
        use std::os::raw::{c_char, c_void};
        // # Safety
        // 调用方保证 dest/src 有效且 n 不超过 dest 容量。
        unsafe extern "C" {
            pub fn memcpy(dest: *mut c_void, src: *const c_void, n: usize);
            pub fn strlen(s: *const c_char) -> usize;
        }
    }
    fn ffi_memcpy_with_check(
        dest_buf: *mut u8,
        dest_buf_len: usize,
        src_str: *const c_char,
    ) -> Result<(), &'static str> {
        if dest_buf.is_null() {
            return Err("目标缓冲区指针为空");
        }
        if src_str.is_null() {
            return Err("源字符串指针为空");
        }
        // # Safety
        // src_str 非空，调用方需保证其指向 NUL 结尾 C 字符串。
        let src_len = unsafe { c_mem::strlen(src_str) };
        let total_needed = src_len + 1;
        if total_needed > dest_buf_len {
            return Err("源数据长度（含终止符\\0）超出目标缓冲区容量");
        }
        // # Safety
        // 已检查 dest_buf/src_str 非空且 total_needed <= dest_buf_len。
        unsafe {
            c_mem::memcpy(
                dest_buf.cast::<c_void>(),
                src_str.cast::<c_void>(),
                total_needed,
            );
        }
        Ok(())
    }
    let src = CString::new("abc").expect("CString::new");
    let mut dest = [0u8; 8];
    assert!(ffi_memcpy_with_check(dest.as_mut_ptr(), dest.len(), src.as_ptr()).is_ok());
    assert_eq!(&dest[..4], b"abc\0");
}

#[test]
#[should_panic(expected = "不符合国标 规则 15.2.7")]
fn rule_15_2_7_reject_unchecked_copy_and_strcat() {
    fn copy_user_data(user_input: &[u8]) {
        let mut buffer = [0u8; 16];
        // 反例：未检查 user_input 长度，长度 32 时会越界写。
        // # Safety
        // 测试只传入长度 8 的数据；原反例传入 32 字节会 UB。
        unsafe {
            ptr::copy_nonoverlapping(user_input.as_ptr(), buffer.as_mut_ptr(), user_input.len());
        }
        assert_eq!(buffer[0], 1);
    }
    let safe_input = [1u8; 8];
    copy_user_data(&safe_input);

    mod c_str {
        use std::os::raw::c_char;
        // # Safety
        // strcat 无边界检查，仅用于定义反例，不实际调用。
        unsafe extern "C" {
            pub fn strcat(dest: *mut c_char, src: *const c_char) -> *mut c_char;
        }
    }
    /// # Safety
    /// 反例函数：无任何边界/空指针校验。
    #[allow(dead_code)]
    unsafe fn unsafe_strcat_no_check(dest_buf: *mut c_char, src_str: *const c_char) {
        // # Safety
        // 原反例未校验空指针/容量/终止符，调用即可能溢出。
        unsafe {
            c_str::strcat(dest_buf, src_str);
        }
    }
    reject(
        "15.2.7",
        "ptr::copy_nonoverlapping / strcat 之前未校验长度、空指针与缓冲区容量，超长输入会造成缓冲区溢出；应使用 copy_from_slice 或先做边界校验",
    );
}

// ---------------------------------------------------------------------------
// 15.3 并发与并行
// ---------------------------------------------------------------------------

static SHARED_STATE_GOOD: AtomicU8 = AtomicU8::new(0);

#[test]
fn rule_15_3_1_atomic_shared_state_good() {
    SHARED_STATE_GOOD.store(0, Ordering::SeqCst);
    let h1 = thread::spawn(|| SHARED_STATE_GOOD.store(1, Ordering::SeqCst));
    let h2 = thread::spawn(|| SHARED_STATE_GOOD.store(2, Ordering::SeqCst));
    if h1.join().is_err() || h2.join().is_err() {
        panic!("工作线程异常");
    }
    let v = SHARED_STATE_GOOD.load(Ordering::SeqCst);
    assert!(v == 1 || v == 2);
}

#[test]
#[should_panic(expected = "不符合国标 规则 15.3.1")]
#[allow(static_mut_refs)]
fn rule_15_3_1_reject_mutable_static() {
    static mut SHARED_STATE_BAD: u8 = 0;
    // # Safety
    // 单线程测试中修改可变静态变量，不存在并发。
    let v = unsafe {
        SHARED_STATE_BAD = 1;
        SHARED_STATE_BAD
    };
    assert_eq!(v, 1);
    let src = "static mut SHARED_STATE: u8 = 0;";
    let violations = rust_coding_rules_gb::check_source(src);
    assert!(violations.iter().any(|v| v.rule == "15.3.1"));
    reject(
        "15.3.1",
        "static mut 在无同步下被多线程读写会产生数据竞争；应使用 AtomicU8 等共享数据结构封装可变全局状态",
    );
}

#[test]
fn rule_15_3_2_thread_safe_counter_good() {
    struct Counter {
        count: Mutex<usize>,
    }
    impl Counter {
        fn new() -> Self {
            Self {
                count: Mutex::new(0),
            }
        }
        fn increment(&self) {
            let mut count = self.count.lock().expect("lock");
            *count += 1;
        }
        fn get_count(&self) -> usize {
            *self.count.lock().expect("lock")
        }
    }
    let counter = Arc::new(Counter::new());
    let mut handles = Vec::new();
    for _ in 0..4 {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..50 {
                counter.increment();
            }
        }));
    }
    for handle in handles {
        if handle.join().is_err() {
            panic!("工作线程异常");
        }
    }
    assert_eq!(counter.get_count(), 200);
}

#[test]
#[should_panic(expected = "不符合国标 规则 15.3.2")]
#[allow(clippy::non_send_fields_in_send_ty, clippy::arc_with_non_send_sync)]
fn rule_15_3_2_reject_unsafe_sync_for_cell() {
    struct Counter {
        val: Cell<usize>,
    }
    // # Safety
    // 反例：Counter 含非线程安全 Cell，此实现实际不安全。
    unsafe impl Sync for Counter {}
    impl Counter {
        fn new() -> Self {
            Self { val: Cell::new(0) }
        }
        fn increment(&self) {
            self.val.set(self.val.get() + 1);
        }
        fn get_count(&self) -> usize {
            self.val.get()
        }
    }
    let counter = Counter::new();
    counter.increment();
    assert_eq!(counter.get_count(), 1);
    let src = "struct C { val: Cell<usize> } unsafe impl Sync for C {}";
    let violations = rust_coding_rules_gb::check_source(src);
    assert!(violations.iter().any(|v| v.rule == "15.3.2"));
    reject(
        "15.3.2",
        "Counter 含 Cell<usize> 等非线程安全字段，却 unsafe impl Sync，多个线程共享会产生数据竞争；不得为非线程安全类型实现 Sync/Send",
    );
}

mod mock_tokio {
    pub mod time {
        pub async fn sleep(_duration: std::time::Duration) {}
    }
}

fn block_on<F: std::future::Future>(future: F) -> F::Output {
    let waker = std::task::Waker::noop();
    let mut cx = std::task::Context::from_waker(waker);
    let mut future = std::pin::pin!(future);
    loop {
        match future.as_mut().poll(&mut cx) {
            std::task::Poll::Ready(v) => return v,
            std::task::Poll::Pending => {},
        }
    }
}

#[test]
fn rule_15_3_3_non_blocking_async_good() {
    async fn read_file_good() {
        mock_tokio::time::sleep(std::time::Duration::from_millis(1)).await;
    }
    block_on(read_file_good());
}

#[test]
#[should_panic(expected = "不符合国标 规则 15.3.3")]
#[allow(clippy::disallowed_methods)]
fn rule_15_3_3_reject_blocking_sleep_in_async() {
    #[allow(dead_code)]
    async fn read_file_bad() {
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    let clippy_config = std::fs::read_to_string("clippy.toml").expect("clippy.toml");
    assert!(clippy_config.contains("std::thread::sleep"));
    reject(
        "15.3.3",
        "在 async 函数中使用 std::thread::sleep 会阻塞执行器线程，其他异步任务无法调度；应使用 tokio::time::sleep(...).await 等非阻塞函数",
    );
}

#[test]
fn rule_15_3_4_atomic_scalar_good() {
    let counter = Arc::new(AtomicUsize::new(0));
    let mut handles = Vec::new();
    for _ in 0..4 {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..250 {
                counter.fetch_add(1, Ordering::Relaxed);
            }
        }));
    }
    for handle in handles {
        if handle.join().is_err() {
            panic!("工作线程异常");
        }
    }
    assert_eq!(counter.load(Ordering::Relaxed), 1000);
}

#[test]
#[should_panic(expected = "不符合国标 规则 15.3.4")]
#[allow(clippy::mutex_atomic, clippy::mutex_integer)]
fn rule_15_3_4_reject_mutex_for_scalar() {
    let counter = Arc::new(Mutex::new(0usize));
    let mut handles = Vec::new();
    for _ in 0..4 {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..250 {
                let mut value = counter.lock().expect("lock");
                *value += 1;
            }
        }));
    }
    for handle in handles {
        if handle.join().is_err() {
            panic!("工作线程异常");
        }
    }
    assert_eq!(*counter.lock().expect("lock"), 1000);
    reject(
        "15.3.4",
        "共享标量 usize 使用 Mutex 保护会带来额外锁开销且语义冗余；应使用对应的原子类型 AtomicUsize",
    );
}

// ---------------------------------------------------------------------------
// 15.4 内存与指针
// ---------------------------------------------------------------------------

#[test]
fn rule_15_4_1_allocation_checks_good() {
    const MAX_BUF_SIZE: usize = 1024 * 1024;
    fn allocate_buffer(requested_size: usize) -> Result<Vec<u8>, &'static str> {
        if requested_size == 0 {
            return Err("requested size cannot be zero");
        }
        let actual_size = std::cmp::min(requested_size, MAX_BUF_SIZE);
        let mut buffer = Vec::new();
        buffer
            .try_reserve(actual_size)
            .map_err(|_| "memory allocation failed")?;
        buffer.resize(actual_size, 0);
        Ok(buffer)
    }
    assert!(allocate_buffer(0).is_err());
    let buf = allocate_buffer(16).expect("allocate 16");
    assert_eq!(buf.len(), 16);
    let capped = allocate_buffer(MAX_BUF_SIZE + 1).expect("allocate capped");
    assert_eq!(capped.len(), MAX_BUF_SIZE);

    fn malloc_checked(size: usize) -> bool {
        // # Safety
        // size 为固定 1024，分配失败返回空指针。
        let ptr = unsafe { libc::malloc(size) };
        if ptr.is_null() {
            false
        } else {
            // # Safety
            // ptr 由 libc::malloc 分配且非空，只释放一次。
            unsafe { libc::free(ptr) };
            true
        }
    }
    assert!(malloc_checked(1024));

    fn allocate_non_null(size: usize) -> Result<NonNull<u8>, &'static str> {
        if size == 0 || size > MAX_BUF_SIZE {
            return Err("invalid allocation size");
        }
        // # Safety
        // size 已校验在 (0, 1MiB] 范围内。
        unsafe {
            let ptr = libc::malloc(size).cast::<u8>();
            NonNull::new(ptr).ok_or("memory allocation failed")
        }
    }
    if let Ok(ptr) = allocate_non_null(1024) {
        // # Safety
        // ptr 由 libc::malloc 分配，只释放一次。
        unsafe { libc::free(ptr.as_ptr().cast::<c_void>()) };
    } else {
        panic!("分配失败");
    }
}

#[test]
#[should_panic(expected = "不符合国标 规则 15.4.1")]
#[allow(clippy::arithmetic_side_effects)]
fn rule_15_4_1_reject_unchecked_allocation_inputs_and_results() {
    // 反例 1：外部输入大小未校验直接 with_capacity。
    fn unchecked_capacity(size: usize) -> Vec<u8> {
        Vec::with_capacity(size)
    }
    let v = unchecked_capacity(8);
    assert_eq!(v.capacity() >= 8, true);

    // 反例 2：malloc 返回值未检查空指针。
    #[allow(dead_code)]
    fn unchecked_malloc_write() {
        let size = usize::MAX;
        // # Safety
        // 反例：malloc(usize::MAX) 极可能返回 null，随后解引用为 UB；仅定义不调用。
        unsafe {
            let ptr = libc::malloc(size).cast::<u8>();
            *ptr = 42;
            libc::free(ptr.cast::<c_void>());
        }
    }

    // 反例 3：申请大小计算 len * size_of 未做溢出校验。
    let result = std::panic::catch_unwind(|| {
        let len: usize = std::hint::black_box(usize::MAX / 2);
        len * std::mem::size_of::<i32>()
    });
    assert!(result.is_err());

    // 反例 4：calloc 返回值未检查。
    #[allow(dead_code)]
    fn unchecked_calloc() {
        // # Safety
        // 反例：未检查 null 即解引用，仅定义不调用。
        unsafe {
            let ptr = libc::calloc(100, std::mem::size_of::<i32>()).cast::<i32>();
            for i in 0..100 {
                *ptr.add(i) = i as i32;
            }
        }
    }
    reject(
        "15.4.1",
        "内存申请必须校验输入大小（非零、上限、乘法溢出）并检查 malloc/calloc/try_reserve 返回值；否则会资源耗尽、空指针解引用或堆溢出",
    );
}

#[test]
fn rule_15_4_2_pointer_memory_valid_good() {
    #[repr(C)]
    struct Foo {
        data: i32,
    }
    /// # Safety
    /// p 必须指向有效可写的 Foo 内存。
    unsafe fn initialize(p: *mut Foo) {
        if !p.is_null() {
            // # Safety
            // p 非空且由调用方保证指向有效可写 Foo。
            unsafe { (*p).data = 123 };
        }
    }
    let foo: Foo = {
        let mut uninit = MaybeUninit::<Foo>::uninit();
        // # Safety
        // uninit 指针有效，initialize 会写入 data 字段。
        unsafe {
            initialize(uninit.as_mut_ptr());
            uninit.assume_init()
        }
    };
    assert_eq!(foo.data, 123);

    // # Safety
    // 分配 100 字节并只在非空时写入，然后释放并置空。
    unsafe {
        let mut buf = libc::malloc(100).cast::<i32>();
        if !buf.is_null() {
            *buf = 42;
        }
        libc::free(buf.cast::<c_void>());
        buf = ptr::null_mut();
        assert!(buf.is_null());
    }

    fn safe_pointer_offset(data: &[u8], offset: isize) -> Option<&u8> {
        let idx = if offset >= 0 {
            offset as usize
        } else {
            data.len().checked_sub((-offset) as usize)?
        };
        data.get(idx)
    }
    let buffer = [1u8, 2, 3, 4, 5];
    assert_eq!(safe_pointer_offset(&buffer, 2), Some(&3));
    assert_eq!(safe_pointer_offset(&buffer, -1), Some(&5));
    assert_eq!(safe_pointer_offset(&buffer, 10), None);
}

#[test]
#[should_panic(expected = "不符合国标 规则 15.4.2")]
fn rule_15_4_2_reject_dangling_and_use_after_free() {
    #[allow(dangling_pointers_from_locals)]
    fn return_stack_address() -> *const i32 {
        let value: i32 = 123;
        &raw const value
    }
    // 反例 1：返回局部变量地址，函数返回后栈帧销毁，指针悬垂；这里不解引用。
    let dangling = return_stack_address();
    assert!(!dangling.is_null());

    // 反例 2：释放后不置空，ptr 仍非 null，后续检查无效。
    // # Safety
    // 分配 100 字节并在单线程中释放。
    let stale = unsafe {
        let p = libc::malloc(100).cast::<i32>();
        if p.is_null() {
            return;
        }
        *p = 10;
        libc::free(p.cast::<c_void>());
        p
    };
    assert!(!stale.is_null());
    reject(
        "15.4.2",
        "返回局部变量地址会产生悬垂指针；free 后不置空会使 is_null 检查失效并导致 use-after-free；释放后应立即置空并在使用前校验",
    );
}

static BOX_DROPS: AtomicUsize = AtomicUsize::new(0);
struct DropCounter;
impl Drop for DropCounter {
    fn drop(&mut self) {
        BOX_DROPS.fetch_add(1, Ordering::SeqCst);
    }
}

#[test]
fn rule_15_4_3_raii_memory_release_good() {
    struct MyBox<T> {
        ptr: NonNull<T>,
    }
    impl<T> MyBox<T> {
        fn new(value: T) -> Self {
            let boxed = Box::new(value);
            Self {
                ptr: NonNull::new(Box::into_raw(boxed)).expect("ptr is null"),
            }
        }
    }
    impl<T> Drop for MyBox<T> {
        fn drop(&mut self) {
            // # Safety
            // ptr 由 Box::into_raw 创建且仅在此处还原释放。
            unsafe {
                let _ = Box::from_raw(self.ptr.as_ptr());
            }
        }
    }
    fn consume_raw(ptr: *mut DropCounter) {
        if ptr.is_null() {
            return;
        }
        // # Safety
        // ptr 由 Box::into_raw 创建，在这里恢复 Box 所有权并自动释放。
        unsafe {
            let _boxed = Box::from_raw(ptr);
        }
    }
    let before = BOX_DROPS.load(Ordering::SeqCst);
    {
        let _my_box = MyBox::new(DropCounter);
    }
    assert_eq!(BOX_DROPS.load(Ordering::SeqCst), before + 1);
    let raw = Box::into_raw(Box::new(DropCounter));
    consume_raw(raw);
    assert_eq!(BOX_DROPS.load(Ordering::SeqCst), before + 2);
}

#[test]
#[should_panic(expected = "不符合国标 规则 15.4.3")]
fn rule_15_4_3_reject_manual_free_leak_and_double_free() {
    // 反例 1：手动 free 两次（不实际运行第二次，避免崩溃）。
    fn double_free_pattern() {
        // # Safety
        // 反例：同一指针释放两次为 UB，仅定义不调用。
        unsafe {
            let buf = libc::malloc(100);
            if buf.is_null() {
                return;
            }
            libc::free(buf);
            libc::free(buf);
        }
    }
    let _ = double_free_pattern;

    // 反例 2：提前 return 遗漏 dealloc。
    fn leak_on_early_return(flag: bool) {
        let layout = Layout::new::<i32>();
        // # Safety
        // layout 合法。
        let ptr = unsafe { alloc(layout).cast::<i32>() };
        if ptr.is_null() {
            return;
        }
        // # Safety
        // 仅在 flag=false 时释放，flag=true 时泄漏。
        unsafe {
            if flag {
                return;
            }
            *ptr = 42;
            dealloc(ptr.cast::<u8>(), layout);
        }
    }
    leak_on_early_return(true);

    // 反例 3：裸指针分配后无任何释放机制。
    fn allocate_raw() -> *mut i32 {
        let layout = Layout::new::<i32>();
        // # Safety
        // layout 合法。
        unsafe { alloc(layout).cast::<i32>() }
    }
    let p = allocate_raw();
    if !p.is_null() {
        // # Safety
        // 手动回收测试指针，避免测试自身泄漏。
        unsafe { dealloc(p.cast::<u8>(), Layout::new::<i32>()) };
    }
    reject(
        "15.4.3",
        "手动 free 容易重复释放或提前返回遗漏释放，裸指针未绑定 Drop 会泄漏；应使用 Box、Vec、Drop 特型等 RAII 模式管理内存",
    );
}

#[test]
fn rule_15_4_4_volatile_clear_sensitive_data_good() {
    fn clear_secret(buf: &mut [u8]) {
        for b in buf {
            // # Safety
            // b 是有效可写字节地址，write_volatile 防止编译器优化删除清零。
            unsafe {
                ptr::write_volatile(b, 0);
            }
        }
    }
    let mut secret = b"top_secret".to_vec();
    clear_secret(&mut secret);
    assert!(secret.iter().all(|&b| b == 0));

    /// # Safety
    /// ptr 必须指向长度为 len 的有效可写字节缓冲区。
    unsafe fn clear_raw_key(ptr: *mut u8, len: usize) {
        for i in 0..len {
            // # Safety
            // i < len，ptr.add(i) 指向有效可写字节；write_volatile 防止优化。
            unsafe {
                ptr.add(i).write_volatile(0);
            }
        }
    }
    let mut key = vec![1u8, 2, 3, 4];
    // # Safety
    // key.as_mut_ptr() 与 key.len() 对应有效缓冲区。
    unsafe { clear_raw_key(key.as_mut_ptr(), key.len()) };
    assert!(key.iter().all(|&b| b == 0));
}

#[test]
#[should_panic(expected = "不符合国标 规则 15.4.4")]
fn rule_15_4_4_reject_plain_zero_and_read_after_drop() {
    // 反例 1：释放 String 后裸指针仍读取堆内存（原代码存在 use-after-free/隐私泄露风险）。
    // 这里不实际调用，仅验证自定义 lint 能识别该模式。
    let bad_drop = r#"
fn leak_password() {
    let password = String::from("secret123");
    let ptr = password.as_ptr();
    let len = password.len();
    drop(password);
    unsafe {
        let leaked = std::slice::from_raw_parts(ptr, len);
        println!("{:?}", std::str::from_utf8(leaked));
    }
}
"#;
    let violations = rust_coding_rules_gb::check_source(bad_drop);
    assert!(violations.iter().any(|v| v.rule == "15.4.4"));

    // 反例 2：普通赋值清零，未使用 write_volatile，编译器可能删除该写入。
    fn clear_key_insecure(buf: &mut [u8]) {
        for b in buf {
            *b = 0;
        }
    }
    let mut key = [9u8; 16];
    clear_key_insecure(&mut key);
    assert!(key.iter().all(|&b| b == 0));
    let bad_clear = "fn clear_key_insecure(buf: &mut [u8]) { for b in buf { *b = 0; } }";
    let violations = rust_coding_rules_gb::check_source(bad_clear);
    assert!(violations.iter().any(|v| v.rule == "15.4.4"));
    reject(
        "15.4.4",
        "普通赋值清零可能被编译器优化删除，String drop 后裸指针读取更是 use-after-free；敏感数据应先处理再使用 write_volatile 逐字节清零",
    );
}
