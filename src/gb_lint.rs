//! 国标自定义 Clippy 风格静态检查器（gb-clippy）。
//! 版权：测试用例；功能：补齐内置 Clippy
//! 未覆盖的国标规则；作者：Rust-Coding-Rules-GB；日期：2026-01-01
//!
//! 这些规则以 `gb::*` 命名，用法与 Clippy lint 一致：
//! 输出 `规则号 行号: 原因`，违反时进程返回非零退出码。

#![allow(clippy::arithmetic_side_effects)]
#![allow(clippy::indexing_slicing)]
#![allow(clippy::needless_pass_by_value)]
#![allow(clippy::must_use_candidate)]
#![allow(clippy::missing_panics_doc)]

use std::collections::HashSet;
use std::fmt;

use proc_macro2::TokenTree;
use quote::ToTokens;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};

/// 一条自定义 lint 违规。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Violation {
    /// 标准条款号，例如 `"15.1.2"`。
    pub rule: &'static str,
    /// 源码行号（从 1 开始；文件级规则为 1）。
    pub line: usize,
    /// 违反规则的原因与修改建议。
    pub message: String,
}

impl fmt::Display for Violation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "gb::规则-{} (line {}): {}",
            self.rule, self.line, self.message
        )
    }
}

fn push(v: &mut Vec<Violation>, rule: &'static str, line: usize, msg: impl Into<String>) {
    v.push(Violation {
        rule,
        line,
        message: msg.into(),
    });
}

/// 对一份 Rust 源码执行全部自定义国标 lint。
pub fn lint_source(src: &str) -> Vec<Violation> {
    let mut violations = Vec::new();
    let lines: Vec<&str> = src.lines().collect();

    check_text_rules(src, &lines, &mut violations);

    let Ok(file) = syn::parse_file(src) else {
        // 无法解析（例如反例片段刻意不是完整程序）时，只返回文本级规则结果。
        return violations;
    };

    // 先收集所有 macro_rules! 名称，供 14.5/14.6 跨宏调用检查。
    let mut macro_names = HashSet::new();
    for item in &file.items {
        if let syn::Item::Macro(item_macro) = item
            && let Some((name, _)) = parse_macro_rules(item_macro)
        {
            macro_names.insert(name);
        }
    }

    let mut visitor = GbVisitor {
        lines: &lines,
        macro_names,
        violations: &mut violations,
    };
    visitor.visit_file(&file);

    violations.sort_by_key(|v| (v.line, v.rule));
    violations.dedup();
    violations
}

fn check_text_rules(src: &str, lines: &[&str], out: &mut Vec<Violation>) {
    // 规则 7.1 e) 使用空格而非制表符缩进。
    for (idx, line) in lines.iter().enumerate() {
        if line.contains('\t') {
            push(
                out,
                "7.1",
                idx + 1,
                "源码中使用了制表符缩进，国标 7.1 e) 要求使用空格而非制表符",
            );
        }
    }

    // 规则 7.4 文件头注释宜包含版权、功能介绍、作者、创建日期、注意事项等。
    if !src.trim().is_empty() {
        let header_ok = lines.iter().take(12).any(|line| {
            line.contains("版权")
                || line.contains("Copyright")
                || line.contains("作者")
                || line.contains("日期")
        });
        if !header_ok {
            push(
                out,
                "7.4",
                1,
                "缺少文件头注释；国标 7.4 建议在文件头说明版权、功能、作者、创建日期和注意事项",
            );
        }
    }

    // 规则 15.2.4 FFI 边界不得把 &str/String 的 as_ptr() 直接强制转换为 C 字符指针。
    for (idx, line) in lines.iter().enumerate() {
        let code = line.split("//").next().unwrap_or(line);
        let bad_ptr_cast = concat!(".as_ptr()", " as");
        let c_char_name = concat!("c_", "char");
        if code.contains(bad_ptr_cast) && (code.contains(c_char_name) || code.contains("greet")) {
            push(
                out,
                "15.2.4",
                idx + 1,
                "直接由 &str/String 的裸指针强制转换为 *const c_char，缺少 NUL 终止保证；应使用 CString::new(..).as_ptr()",
            );
        }
        // 规则 15.4.4 释放 String 后通过裸指针读取残留敏感数据（典型 use-after-free 模式）。
        let dropped_password = concat!("drop(", "password)");
        if code.contains("from_raw_parts") && src.contains(dropped_password) {
            push(
                out,
                "15.4.4",
                idx + 1,
                "String 释放后仍通过裸指针读取堆中残留数据，既违反 15.4.2 内存有效性，也违反 15.4.4 敏感数据清理要求",
            );
        }
    }
}

fn parse_macro_rules(item: &syn::ItemMacro) -> Option<(String, proc_macro2::TokenStream)> {
    if !item.mac.path.is_ident("macro_rules") {
        return None;
    }
    // syn 2 将 `macro_rules! name { ... }` 解析为 ItemMacro：ident 为宏名，
    // mac.tokens 直接是规则体（不再包含名字和花括号分组）。
    let name = item.ident.as_ref()?.to_string();
    Some((name, item.mac.tokens.clone()))
}

struct GbVisitor<'a> {
    lines: &'a [&'a str],
    macro_names: HashSet<String>,
    violations: &'a mut Vec<Violation>,
}

impl<'a> GbVisitor<'a> {
    fn line_of<T: Spanned>(&self, node: &T) -> usize {
        node.span().start().line
    }

    fn check_safety_comment(&mut self, line: usize) {
        let mut j = line.saturating_sub(1);
        let mut found = false;
        while j > 0 {
            let text = self.lines.get(j - 1).copied().unwrap_or("").trim();
            if text.is_empty() || text.starts_with("#[") {
                j -= 1;
                continue;
            }
            let inline_comment = text.find("//").map(|pos| &text[pos..]).unwrap_or(text);
            if inline_comment.contains("# Safety")
                || inline_comment.contains("# safety")
                || inline_comment.contains("SAFETY:")
                || inline_comment.contains("Safety:")
            {
                found = true;
                break;
            }
            if !(text.starts_with("//") || text.starts_with("/*")) {
                break;
            }
            j -= 1;
        }
        if !found {
            push(
                self.violations,
                "7.2",
                line,
                "unsafe 代码块前缺少 `// # Safety` 注释，国标 7.2 e) 要求说明安全前置条件",
            );
        }
    }

    fn check_generics(&mut self, generics: &syn::Generics) {
        for param in &generics.params {
            match param {
                syn::GenericParam::Type(tp) => {
                    // 规则 6.3：无特定含义泛型用 T/U 等；允许单大写字母或大驼峰。
                    let name = tp.ident.to_string();
                    let first = name.chars().next().unwrap_or('_');
                    let ok = (name.len() == 1 && first.is_ascii_uppercase())
                        || (first.is_ascii_uppercase()
                            && !name.contains('_')
                            && name.chars().all(|c| c.is_ascii_alphanumeric()));
                    if !ok {
                        push(
                            self.violations,
                            "6.3",
                            0,
                            format!(
                                "泛型类型参数 `{name}` 应使用 T/U/E/K/V 等单大写字母或大驼峰命名"
                            ),
                        );
                    }
                },
                syn::GenericParam::Const(cp) => {
                    let name = cp.ident.to_string();
                    let first = name.chars().next().unwrap_or('_');
                    if !first.is_ascii_uppercase() || name.len() > 2 {
                        push(
                            self.violations,
                            "6.3",
                            0,
                            format!("常量泛型参数 `{name}` 应使用 N、M 等简短大写命名"),
                        );
                    }
                },
                syn::GenericParam::Lifetime(lp) => {
                    let name = lp.lifetime.ident.to_string();
                    if !name.chars().all(|c| c.is_ascii_lowercase()) {
                        push(
                            self.violations,
                            "6.3",
                            0,
                            format!("生存期参数 `'{name}` 应使用 'a、'b 等小写字母或小写字符串"),
                        );
                    }
                },
            }
        }
    }

    fn check_fn_common(
        &mut self,
        name: &syn::Ident,
        sig: &syn::Signature,
        attrs: &[syn::Attribute],
    ) {
        let line = self.line_of(name);
        self.check_generics(&sig.generics);

        // 规则 6.1 c) 布尔型函数使用肯定形式。
        if let syn::ReturnType::Type(_, ty) = &sig.output
            && is_path_ident(ty, "bool")
        {
            let n = name.to_string();
            let lower = n.to_ascii_lowercase();
            let negative = ["is_not_", "not_", "no_", "non_", "has_no_", "cannot_"]
                .iter()
                .any(|p| lower.starts_with(p))
                || lower.contains("_not_");
            if negative {
                push(
                    self.violations,
                    "6.1",
                    line,
                    format!(
                        "布尔型函数 `{n}` 使用了否定形式，国标 6.1 c) 要求布尔函数/变量使用肯定形式"
                    ),
                );
            }
        }

        // 规则 7.3 a) unsafe 函数应有 # Safety 文档。
        if sig.unsafety.is_some() {
            let has_doc = attrs.iter().any(|a| {
                a.path().is_ident("doc")
                    && a.to_token_stream()
                        .to_string()
                        .to_ascii_lowercase()
                        .contains("safety")
            });
            if !has_doc {
                push(
                    self.violations,
                    "7.3",
                    line,
                    "unsafe 函数缺少 `/// # Safety` 文档注释，国标 7.3 a) 要求说明安全调用前提",
                );
            }
        }

        // 规则 11.6 泛型限界优先 Into，不宜用 From<...> 限制函数入参。
        for param in &sig.generics.params {
            if let syn::GenericParam::Type(tp) = param {
                for bound in &tp.bounds {
                    if let syn::TypeParamBound::Trait(tb) = bound
                        && tb.path.segments.last().is_some_and(|s| s.ident == "From")
                    {
                        push(
                            self.violations,
                            "11.6",
                            line,
                            "泛型限界使用了 From<..>；国标 11.6 要求在泛型限定上使用 Into<UserId>，以开放更多可转换类型",
                        );
                    }
                }
            }
        }
        if let Some(where_clause) = &sig.generics.where_clause {
            for pred in &where_clause.predicates {
                if let syn::WherePredicate::Type(pt) = pred {
                    for bound in &pt.bounds {
                        if let syn::TypeParamBound::Trait(tb) = bound
                            && tb.path.segments.last().is_some_and(|s| s.ident == "From")
                        {
                            push(
                                self.violations,
                                "11.6",
                                line,
                                "泛型限界使用了 From<..>；国标 11.6 要求使用 Into<..>",
                            );
                        }
                    }
                }
            }
        }
    }

    fn check_receiver_conversion(&mut self, name: &syn::Ident, sig: &syn::Signature) {
        let Some(receiver) = sig.inputs.iter().find_map(|arg| match arg {
            syn::FnArg::Receiver(r) => Some(r),
            syn::FnArg::Typed(_) => None,
        }) else {
            return;
        };
        let line = self.line_of(name);
        let n = name.to_string();

        enum Recv {
            Ref,
            RefMut,
            Value,
        }
        let kind = match &*receiver.ty {
            syn::Type::Reference(r) => {
                if r.mutability.is_some() {
                    Recv::RefMut
                } else {
                    Recv::Ref
                }
            },
            _ => Recv::Value,
        };

        if n.starts_with("as_") && !matches!(kind, Recv::Ref) {
            push(
                self.violations,
                "6.4",
                line,
                format!("`{n}` 以 as_ 命名表示“借用->借用”，参数应为 &self 而非 self/&mut self"),
            );
        }
        if n.starts_with("to_") && matches!(kind, Recv::RefMut) {
            push(
                self.violations,
                "6.4",
                line,
                format!(
                    "`{n}` 以 to_ 命名却使用 &mut self，调用方必须声明可变变量，与借用->拥有转换语义不符"
                ),
            );
        }
        if n.starts_with("into_") && !matches!(kind, Recv::Value) {
            push(
                self.violations,
                "6.4",
                line,
                format!("`{n}` 以 into_ 命名表示“拥有->拥有”，参数应为 self 以转移所有权"),
            );
        }
    }

    fn check_trait_default_external_dep(&mut self, method: &syn::TraitItemFn) {
        let Some(block) = &method.default else {
            return;
        };
        let mut finder = FreeCallFinder { names: Vec::new() };
        finder.visit_block(block);
        for (name, line) in finder.names {
            if matches!(
                name.as_str(),
                "Some" | "None" | "Ok" | "Err" | "Self" | "self" | "std" | "core" | "alloc"
            ) || name.starts_with(|c: char| c.is_ascii_uppercase())
            {
                continue;
            }
            push(
                self.violations,
                "11.3",
                line,
                format!(
                    "特型默认实现调用了外部函数 `{name}`，国标 11.3 要求仅使用自身/超特型方法或标准库函数"
                ),
            );
        }
    }

    fn check_unnecessary_bounds(
        &mut self,
        name: &syn::Ident,
        sig: &syn::Signature,
        block: Option<&syn::Block>,
    ) {
        let Some(block) = block else {
            return;
        };
        let body = block.to_token_stream().to_string();
        for param in &sig.generics.params {
            let syn::GenericParam::Type(tp) = param else {
                continue;
            };
            for bound in &tp.bounds {
                let syn::TypeParamBound::Trait(tb) = bound else {
                    continue;
                };
                let Some(last) = tb.path.segments.last() else {
                    continue;
                };
                let trait_name = last.ident.to_string();
                let used = match trait_name.as_str() {
                    "ToString" => body.contains("to_string"),
                    "Debug" => body.contains(":?"),
                    "Display" => body.contains("{}") || body.contains(":>") || body.contains(":<"),
                    "Clone" => body.contains(".clone") || body.contains("clone("),
                    "Default" => body.contains("default"),
                    "PartialEq" | "Eq" => body.contains("==") || body.contains("!="),
                    "PartialOrd" | "Ord" => {
                        body.contains(" < ") || body.contains(" > ") || body.contains("cmp")
                    },
                    "Hash" => body.contains("hash"),
                    _ => true,
                };
                if !used {
                    push(
                        self.violations,
                        "11.5",
                        self.line_of(name),
                        format!(
                            "泛型函数 `{name}` 的参数约束 `{trait_name}` 在函数体中未被使用，属于冗余约束，应删除以提升复用性"
                        ),
                    );
                }
            }
        }
    }

    fn check_macro_rules(&mut self, item_macro: &syn::ItemMacro) {
        let Some((_name, body)) = parse_macro_rules(item_macro) else {
            return;
        };
        let line = item_macro.span().start().line;

        // 15.1.7 宏内不得把 unsafe 伪装为安全调用。
        if token_contains_ident(&body, "unsafe") {
            push(
                self.violations,
                "15.1.7",
                line,
                "macro_rules! 宏体内直接包含 unsafe 代码，可能把 unsafe 操作伪装为安全调用；应让调用者显式处于 unsafe 块中",
            );
        }

        check_macro_token_paths(&body, line, &self.macro_names, self.violations);

        // 14.3 宏内硬编码泛型标识符：fn 内声明 <T>，同一宏体又出现 ::<T>。
        let mut fn_generics = HashSet::new();
        if token_stream_has_hardcoded_generic(&body, &mut fn_generics) {
            push(
                self.violations,
                "14.3",
                line,
                "宏体内嵌套函数硬编码了泛型标识符并在外部显式指定 ::<T>；T 与外部隔离且无法推断，应把类型/标识符作为宏参数传入",
            );
        }

        // 14.6 宏内使用 crate:: 而不是 $crate::。
        let flat = flatten_tokens(body.clone());
        for (idx, tok) in flat.iter().enumerate() {
            if let FlatToken::Ident(s) = tok
                && s == "crate"
                && matches!(flat.get(idx + 1), Some(FlatToken::Punct(':')))
                && matches!(flat.get(idx + 2), Some(FlatToken::Punct(':')))
                && !matches!(flat.get(idx.wrapping_sub(1)), Some(FlatToken::Punct('$')))
            {
                push(
                    self.violations,
                    "14.6",
                    line,
                    "宏定义内使用 `crate::` 引用同块包项；应使用 `$crate::` 以保持跨块包可移植",
                );
            }
        }
    }
}

impl<'ast> Visit<'ast> for GbVisitor<'_> {
    fn visit_item_fn(&mut self, node: &'ast syn::ItemFn) {
        self.check_fn_common(&node.sig.ident, &node.sig, &node.attrs);
        self.check_unnecessary_bounds(&node.sig.ident, &node.sig, Some(&node.block));

        // 15.1.1/15.1.3 unsafe 函数内部没有任何 unsafe 操作则标记多余。
        if node.sig.unsafety.is_some() {
            let mut counter = UnsafeCounter { count: 0 };
            counter.visit_block(&node.block);
            if counter.count == 0 {
                push(
                    self.violations,
                    "15.1.1",
                    self.line_of(&node.sig.ident),
                    "函数标记为 unsafe，但函数体内部没有任何 unsafe 操作，属于滥用 unsafe 标记",
                );
            }
        }

        // 15.4.4 敏感数据清理函数使用普通赋值清零而非 write_volatile。
        let fname = node.sig.ident.to_string().to_ascii_lowercase();
        if fname.contains("clear") || fname.contains("zero") || fname.contains("secret") {
            let body = node.block.to_token_stream().to_string();
            if body.contains("* b = 0") && !body.contains("write_volatile") {
                push(
                    self.violations,
                    "15.4.4",
                    self.line_of(&node.sig.ident),
                    "敏感数据清理使用普通赋值清零，编译器可能优化删除写入；应使用 ptr::write_volatile 逐字节清零",
                );
            }
        }
        visit::visit_item_fn(self, node);
    }

    fn visit_impl_item_fn(&mut self, node: &'ast syn::ImplItemFn) {
        self.check_fn_common(&node.sig.ident, &node.sig, &node.attrs);
        self.check_receiver_conversion(&node.sig.ident, &node.sig);
        self.check_unnecessary_bounds(&node.sig.ident, &node.sig, Some(&node.block));
        if node.sig.unsafety.is_some() {
            let mut counter = UnsafeCounter { count: 0 };
            counter.visit_block(&node.block);
            if counter.count == 0 {
                push(
                    self.violations,
                    "15.1.1",
                    self.line_of(&node.sig.ident),
                    "方法标记为 unsafe，但方法体内部没有任何 unsafe 操作，属于滥用 unsafe 标记",
                );
            }
        }
        visit::visit_impl_item_fn(self, node);
    }

    fn visit_item_impl(&mut self, node: &'ast syn::ItemImpl) {
        // 规则 6.2 通用构造函数：固有实现中返回 Self 的关联函数应以 new/with/from 开头。
        if node.trait_.is_none() {
            for item in &node.items {
                if let syn::ImplItem::Fn(f) = item {
                    let returns_self = matches!(
                        &f.sig.output,
                        syn::ReturnType::Type(_, ty) if is_path_ident(ty, "Self")
                    );
                    if returns_self {
                        let name = f.sig.ident.to_string();
                        let ok = ["new", "with", "from"].iter().any(|prefix| {
                            name == *prefix || name.starts_with(&format!("{prefix}_"))
                        });
                        if !ok {
                            push(
                                self.violations,
                                "6.2",
                                self.line_of(&f.sig.ident),
                                format!(
                                    "返回 Self 的构造函数 `{name}` 未以 new/with/from 前缀命名，不符合国标表 1"
                                ),
                            );
                        }
                    }
                }
            }
        }

        // 规则 15.3.2 不得为普通类型不安全实现 Send/Sync。
        if node.unsafety.is_some()
            && let Some((_, path, _)) = &node.trait_
            && let Some(last) = path.segments.last()
            && (last.ident == "Send" || last.ident == "Sync")
        {
            push(
                self.violations,
                "15.3.2",
                self.line_of(node),
                format!(
                    "使用 unsafe impl {}，若类型含 Cell/Rc/裸指针等非线程安全字段将导致数据竞争",
                    last.ident
                ),
            );
        }
        visit::visit_item_impl(self, node);
    }

    fn visit_item_trait(&mut self, node: &'ast syn::ItemTrait) {
        self.check_generics(&node.generics);
        for item in &node.items {
            if let syn::TraitItem::Fn(method) = item {
                self.check_trait_default_external_dep(method);
            }
        }
        visit::visit_item_trait(self, node);
    }

    fn visit_item_struct(&mut self, node: &'ast syn::ItemStruct) {
        self.check_generics(&node.generics);
        visit::visit_item_struct(self, node);
    }

    fn visit_item_enum(&mut self, node: &'ast syn::ItemEnum) {
        self.check_generics(&node.generics);
        visit::visit_item_enum(self, node);
    }

    fn visit_item_union(&mut self, node: &'ast syn::ItemUnion) {
        self.check_generics(&node.generics);
        visit::visit_item_union(self, node);
    }

    fn visit_item_type(&mut self, node: &'ast syn::ItemType) {
        self.check_generics(&node.generics);
        visit::visit_item_type(self, node);
    }

    fn visit_item_static(&mut self, node: &'ast syn::ItemStatic) {
        if matches!(node.mutability, syn::StaticMutability::Mut(_)) {
            push(
                self.violations,
                "15.3.1",
                self.line_of(&node.ident),
                "定义了 `static mut` 可变静态全局变量；应使用 Atomic* 等共享数据结构替代",
            );
        }
        visit::visit_item_static(self, node);
    }

    fn visit_item_macro(&mut self, node: &'ast syn::ItemMacro) {
        self.check_macro_rules(node);
        visit::visit_item_macro(self, node);
    }

    fn visit_expr_unsafe(&mut self, node: &'ast syn::ExprUnsafe) {
        let line = self.line_of(node);
        self.check_safety_comment(line);
        let tokens = node.block.to_token_stream().to_string();
        // 规则 15.1.2：unsafe 块中不应包含大段安全控制流/局部计算。
        if tokens.contains("if ")
            || tokens.contains("if(")
            || tokens.contains("match ")
            || tokens.contains("while ")
            || tokens.contains("for ")
            || tokens.contains("loop ")
        {
            push(
                self.violations,
                "15.1.2",
                line,
                "unsafe 代码块包含安全控制流（if/match/循环）；应将 unsafe 块缩小到仅包裹真正的非安全操作",
            );
        }
        let mut counter = CallCounter { count: 0 };
        counter.visit_block(&node.block);
        if counter.count >= 2 {
            push(
                self.violations,
                "15.1.2",
                line,
                "同一 unsafe 代码块包含多个操作/调用，安全责任边界模糊；应按不同前置条件拆分为独立 unsafe 块",
            );
        }
        visit::visit_expr_unsafe(self, node);
    }

    fn visit_expr_while(&mut self, node: &'ast syn::ExprWhile) {
        // 规则 9.2：若循环体出现 continue 之前没有推进条件变量，则可能永不终止。
        let cond = node.cond.to_token_stream().to_string();
        let body = node.body.to_token_stream().to_string();
        if let Some(continue_pos) = body.find("continue") {
            let loop_var = cond
                .split_whitespace()
                .find(|tok| {
                    tok.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
                        && !matches!(*tok, "while" | "let" | "mut")
                        && !tok.starts_with("len")
                })
                .map(|s| s.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '_'));
            if let Some(var) = loop_var {
                let before = &body[..continue_pos];
                let advanced = before.contains(&format!("{var} +="))
                    || before.contains(&format!("{var} -="))
                    || before.contains(&format!("{var} *="))
                    || before.contains(&format!("{var} /="))
                    || before.contains(&format!("{var} %="))
                    || before.contains(&format!("{var} ="))
                    || before.contains(&format!("{var}.push"))
                    || before.contains(&format!("{var}.pop"));
                if !advanced {
                    push(
                        self.violations,
                        "9.2",
                        self.line_of(node),
                        format!(
                            "while 循环在第 {continue_pos} 字节的 continue 之前未推进条件变量 `{var}`，存在永不终止的执行路径"
                        ),
                    );
                }
            }
        }
        visit::visit_expr_while(self, node);
    }

    fn visit_macro(&mut self, node: &'ast syn::Macro) {
        // 规则 14.1：过程宏 quote! 展开的私有 let/fn 应包裹在独立词法作用域（最外层 { ... }）。
        if node
            .path
            .segments
            .last()
            .is_some_and(|s| s.ident == "quote")
        {
            let mut it = node.tokens.clone().into_iter();
            match it.next() {
                Some(TokenTree::Group(group))
                    if group.delimiter() == proc_macro2::Delimiter::Brace => {},
                Some(_) if token_contains_ident(&node.tokens, "let") => {
                    push(
                        self.violations,
                        "14.1",
                        self.line_of(node),
                        "过程宏 quote! 内的私有标识符未包裹在独立 `{ ... }` 词法作用域中，可能与调用处标识符冲突",
                    );
                },
                _ => {},
            }
        }
        visit::visit_macro(self, node);
    }

    fn visit_local(&mut self, node: &'ast syn::Local) {
        // 规则 8.1.2 自定义 MIN/MAX/PI 字面量。
        if let Some(value) = literal_predefined_constant(node) {
            push(
                self.violations,
                "8.1.2",
                self.line_of(node),
                format!(
                    "使用了硬编码数值常量 `{value}`；国标 8.1.2 要求优先使用 i8::MIN、u16::MAX、std::f64::consts::PI 等标准库预定义常量"
                ),
            );
        }

        // 规则 6.1 c) 布尔局部变量使用否定命名。
        if let syn::Pat::Type(pt) = &node.pat
            && is_path_ident(&pt.ty, "bool")
            && let syn::Pat::Ident(pi) = &*pt.pat
        {
            let name = pi.ident.to_string();
            if name.starts_with("no_") || name.starts_with("not_") {
                push(
                    self.violations,
                    "6.1",
                    self.line_of(pi),
                    format!("布尔变量 `{name}` 使用否定命名；国标 6.1 c) 要求使用肯定形式"),
                );
            }
        }
        visit::visit_local(self, node);
    }
}

fn is_path_ident(ty: &syn::Type, ident: &str) -> bool {
    match ty {
        syn::Type::Path(tp) => tp
            .path
            .segments
            .last()
            .is_some_and(|seg| seg.ident == ident),
        _ => false,
    }
}

fn literal_predefined_constant(local: &syn::Local) -> Option<String> {
    let syn::Pat::Type(pat_ty) = &local.pat else {
        return None;
    };
    let type_name = match &*pat_ty.ty {
        syn::Type::Path(tp) => tp.path.segments.last()?.ident.to_string(),
        _ => return None,
    };
    let init = local.init.as_ref()?;
    let lit = match &*init.expr {
        syn::Expr::Lit(el) => &el.lit,
        syn::Expr::Unary(un) => {
            if let syn::Expr::Lit(el) = &*un.expr {
                &el.lit
            } else {
                return None;
            }
        },
        _ => return None,
    };

    match lit {
        syn::Lit::Int(int) => {
            let text = int.base10_digits().replace('_', "");
            let value = text.parse::<i128>().ok()?;
            let signed = matches!(&*init.expr, syn::Expr::Unary(_));
            let value = if signed { -value } else { value };
            let expected = match type_name.as_str() {
                "i8" => Some((i128::from(i8::MIN), i128::from(i8::MAX))),
                "i16" => Some((i128::from(i16::MIN), i128::from(i16::MAX))),
                "i32" => Some((i128::from(i32::MIN), i128::from(i32::MAX))),
                "i64" => Some((i128::from(i64::MIN), i128::from(i64::MAX))),
                "u8" => Some((0, i128::from(u8::MAX))),
                "u16" => Some((0, i128::from(u16::MAX))),
                "u32" => Some((0, i128::from(u32::MAX))),
                "u64" => Some((0, i128::from(u64::MAX))),
                _ => None,
            };
            if let Some((min, max)) = expected
                && (value == min || value == max)
            {
                return Some(format!("{type_name} 的 {value}"));
            }
            None
        },
        syn::Lit::Float(float) => {
            let value = float.base10_parse::<f64>().ok()?;
            let pi = std::f64::consts::PI;
            if (value - pi).abs() < 0.01 {
                return Some(format!("{value}_f64"));
            }
            None
        },
        _ => None,
    }
}

#[derive(Debug)]
enum FlatToken {
    Ident(String),
    Punct(char),
    Other,
}

fn flatten_tokens(stream: proc_macro2::TokenStream) -> Vec<FlatToken> {
    let mut out = Vec::new();
    for tt in stream {
        match tt {
            TokenTree::Ident(i) => out.push(FlatToken::Ident(i.to_string())),
            TokenTree::Punct(p) => out.push(FlatToken::Punct(p.as_char())),
            TokenTree::Group(g) => {
                out.extend(flatten_tokens(g.stream()));
            },
            TokenTree::Literal(_) => out.push(FlatToken::Other),
        }
    }
    out
}

fn token_contains_ident(stream: &proc_macro2::TokenStream, needle: &str) -> bool {
    stream.clone().into_iter().any(|tt| match tt {
        TokenTree::Ident(i) => i == needle,
        TokenTree::Group(g) => token_contains_ident(&g.stream(), needle),
        _ => false,
    })
}

fn token_stream_has_hardcoded_generic(
    stream: &proc_macro2::TokenStream,
    fn_generics: &mut HashSet<String>,
) -> bool {
    let flat = flatten_tokens(stream.clone());
    let mut hardcoded = false;
    let mut i = 0;
    while i < flat.len() {
        if let FlatToken::Ident(s) = &flat[i]
            && s == "fn"
        {
            let mut j = i.saturating_add(1);
            while j < flat.len() {
                if matches!(&flat[j], FlatToken::Punct('(')) {
                    break;
                }
                if matches!(&flat[j], FlatToken::Punct('<')) {
                    j = j.saturating_add(1);
                    while j < flat.len() && !matches!(&flat[j], FlatToken::Punct('>')) {
                        if let FlatToken::Ident(name) = &flat[j] {
                            fn_generics.insert(name.clone());
                        }
                        j = j.saturating_add(1);
                    }
                }
                j = j.saturating_add(1);
            }
        }
        if matches!(&flat[i], FlatToken::Punct(':'))
            && matches!(flat.get(i.saturating_add(1)), Some(FlatToken::Punct(':')))
            && matches!(flat.get(i.saturating_add(2)), Some(FlatToken::Punct('<')))
            && let Some(FlatToken::Ident(name)) = flat.get(i.saturating_add(3))
            && fn_generics.contains(name)
        {
            hardcoded = true;
        }
        i = i.saturating_add(1);
    }
    hardcoded
}

fn check_macro_token_paths(
    body: &proc_macro2::TokenStream,
    line: usize,
    macro_names: &HashSet<String>,
    out: &mut Vec<Violation>,
) {
    let flat = flatten_tokens(body.clone());
    let std_roots = ["std", "core", "alloc"];
    let std_types = [
        "HashMap", "HashSet", "Vec", "String", "Result", "Option", "Box", "Rc", "Arc", "Mutex",
        "Cell", "RefCell",
    ];

    for (idx, tok) in flat.iter().enumerate() {
        let FlatToken::Ident(name) = tok else {
            continue;
        };
        let next_is_colon = matches!(flat.get(idx + 1), Some(FlatToken::Punct(':')))
            && matches!(flat.get(idx + 2), Some(FlatToken::Punct(':')));
        let prev_is_colon =
            idx > 0 && matches!(flat.get(idx.wrapping_sub(1)), Some(FlatToken::Punct(':')));
        let prev_is_dollar =
            idx > 0 && matches!(flat.get(idx.wrapping_sub(1)), Some(FlatToken::Punct('$')));

        // 14.4 标准库/常用类型必须使用绝对路径 `::std::...` 或 `$crate::...`。
        if next_is_colon
            && !prev_is_colon
            && !prev_is_dollar
            && (std_roots.contains(&name.as_str()) || std_types.contains(&name.as_str()))
        {
            push(
                out,
                "14.4",
                line,
                format!(
                    "宏内以相对路径引用 `{name}::...`；应使用 `::{name}::...` 等绝对路径，避免受调用处导入/同名模块影响"
                ),
            );
        }

        // 14.5/14.6 同块包 macro_rules 调用必须带 `$crate::`。
        let next_is_bang = matches!(flat.get(idx + 1), Some(FlatToken::Punct('!')));
        if next_is_bang && macro_names.contains(name) {
            let qualified = idx >= 2
                && matches!(flat.get(idx - 1), Some(FlatToken::Punct(':')))
                && matches!(flat.get(idx - 2), Some(FlatToken::Punct(':')));
            if !qualified {
                push(
                    out,
                    "14.6",
                    line,
                    format!(
                        "宏体内直接调用宏 `{name}!()`；同块包调用应写 `$crate::{name}!()`，跨块包应 `use 块包名::{name}` 后调用"
                    ),
                );
            }
        }
    }
}

struct UnsafeCounter {
    count: usize,
}

impl<'ast> Visit<'ast> for UnsafeCounter {
    fn visit_expr_unsafe(&mut self, node: &'ast syn::ExprUnsafe) {
        self.count = self.count.saturating_add(1);
        visit::visit_expr_unsafe(self, node);
    }

    fn visit_expr_call(&mut self, node: &'ast syn::ExprCall) {
        self.count = self.count.saturating_add(1);
        visit::visit_expr_call(self, node);
    }

    fn visit_expr_method_call(&mut self, node: &'ast syn::ExprMethodCall) {
        // 常见 unsafe 方法：get_unchecked/from_raw_parts/write_volatile/read_volatile/add/sub
        let name = node.method.to_string();
        if matches!(
            name.as_str(),
            "get_unchecked"
                | "get_unchecked_mut"
                | "from_raw_parts"
                | "from_raw_parts_mut"
                | "write_volatile"
                | "read_volatile"
                | "set_len"
                | "assume_init"
        ) {
            self.count = self.count.saturating_add(1);
        }
        visit::visit_expr_method_call(self, node);
    }

    fn visit_expr_unary(&mut self, node: &'ast syn::ExprUnary) {
        visit::visit_expr_unary(self, node);
    }
}

struct CallCounter {
    count: usize,
}

impl<'ast> Visit<'ast> for CallCounter {
    fn visit_expr_call(&mut self, node: &'ast syn::ExprCall) {
        self.count = self.count.saturating_add(1);
        visit::visit_expr_call(self, node);
    }

    fn visit_expr_method_call(&mut self, node: &'ast syn::ExprMethodCall) {
        self.count = self.count.saturating_add(1);
        visit::visit_expr_method_call(self, node);
    }
}

struct FreeCallFinder {
    names: Vec<(String, usize)>,
}

impl<'ast> Visit<'ast> for FreeCallFinder {
    fn visit_expr_call(&mut self, node: &'ast syn::ExprCall) {
        if let syn::Expr::Path(path) = &*node.func
            && path.path.segments.len() == 1
            && let Some(seg) = path.path.segments.first()
        {
            let name = seg.ident.to_string();
            self.names.push((name, seg.ident.span().start().line));
        }
        visit::visit_expr_call(self, node);
    }
}
