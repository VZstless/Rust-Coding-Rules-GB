//! 规则 14.1 正例：过程宏内定义的私有标识符包裹在独立词法作用域内。
//! 版权：测试用例；功能：验证过程宏卫生性；作者：Rust-Coding-Rules-GB；日期：2026-01-01

use proc_macro::TokenStream;
use quote::quote;

/// 展开为独立词法作用域，内部标识符使用本宏专属前缀。
#[proc_macro]
pub fn my_hygienic_macro(_input: TokenStream) -> TokenStream {
    let expanded = quote! {
        {
            let _my_hygienic_x = 999;
            let _my_hygienic_local = "hello from hygienic macro";

            fn _my_hygienic_internal_helper() -> i32 {
                42
            }

            println!("宏内变量 _my_hygienic_x: {}", _my_hygienic_x);
            println!("宏内变量 _my_hygienic_local: {}", _my_hygienic_local);
            println!("宏内函数返回值: {}", _my_hygienic_internal_helper());
        }
    };
    expanded.into()
}
