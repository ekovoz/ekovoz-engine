//! Verificadores Estructurales AST L0 (Rust `syn` + JS lexer/descent + Anti-Placeholder) (`SLICE-EKO-V2K-04`, `D12-V2K+`).
//!
//! Extraído desde `traceability.rs` manteniendo `pub use` re-exportado para paridad 1:1 y
//! habilitando las guardas Anti-Goodhart (`D13-V2K+`) sin acoplar el cargador de matriz TSV.

use editorial_core::enforces_here;
use std::fs;
use std::path::{Path, PathBuf};

pub const TOTAL_REQ_BIB_V2_SECTIONS: usize = 24;
pub const TOTAL_CANONICAL_V2_DECISIONS: usize = 8;

/// Visitante AST real (`syn::visit::Visit`, `SLICE-EKO-V2LEB-07`) que detecta atributos `#[ignore]`/`#[ignore = "..."]`,
/// `#[cfg(false)]`/`#[cfg(any())]`, macros `todo!`/`unimplemented!`, y tests vacíos/mudos sin falsos positivos ni evasiones textuales.
struct AntiPlaceholderVisitor<'a> {
    file_path: &'a str,
    violations: Vec<String>,
}

impl<'a> AntiPlaceholderVisitor<'a> {
    fn attr_is_ignore_or_cfg_false(attr: &syn::Attribute) -> Option<&'static str> {
        let path_ident = attr
            .path()
            .segments
            .last()
            .map(|s| s.ident.to_string())
            .unwrap_or_default();
        if path_ident == "ignore" {
            let is_heavy_lane = matches!(
                &attr.meta,
                syn::Meta::NameValue(nv)
                    if matches!(
                        &nv.value,
                        syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(s), .. })
                            if s.value().starts_with("heavy:")
                    )
            );
            if !is_heavy_lane {
                return Some("forbidden #[ignore] attribute");
            }
        }
        if path_ident == "cfg"
            && let syn::Meta::List(ml) = &attr.meta
        {
            let compact: String = ml
                .tokens
                .to_string()
                .chars()
                .filter(|c| !c.is_whitespace())
                .collect();
            if compact == "false"
                || compact == "any()"
                || compact == "all(false)"
                || compact == "not(all())"
            {
                return Some("forbidden #[cfg(false/any())] dead test gate");
            }
        }
        None
    }

    fn has_test_attr(attrs: &[syn::Attribute]) -> bool {
        attrs.iter().any(|attr| {
            attr.path()
                .segments
                .last()
                .map(|s| s.ident == "test")
                .unwrap_or(false)
        })
    }
}

impl<'ast, 'a> syn::visit::Visit<'ast> for AntiPlaceholderVisitor<'a> {
    fn visit_attribute(&mut self, attr: &'ast syn::Attribute) {
        if let Some(reason) = Self::attr_is_ignore_or_cfg_false(attr) {
            self.violations
                .push(format!("{}: {}", self.file_path, reason));
        }
        syn::visit::visit_attribute(self, attr);
    }

    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        if let Some(seg) = mac.path.segments.last() {
            let ident = seg.ident.to_string();
            if ident == "todo" || ident == "unimplemented" {
                self.violations
                    .push(format!("{}: forbidden {}!() macro call", self.file_path, ident));
            }
        }
        syn::visit::visit_macro(self, mac);
    }

    fn visit_item_fn(&mut self, item_fn: &'ast syn::ItemFn) {
        if Self::has_test_attr(&item_fn.attrs)
            && (!block_has_substantive_stmt(&item_fn.block)
                || !block_contains_assertion_or_verifier(&item_fn.block))
        {
            self.violations.push(format!(
                "{}: #[test] fn '{}' has empty/mute tuple body without assertions",
                self.file_path, item_fn.sig.ident
            ));
        }
        syn::visit::visit_item_fn(self, item_fn);
    }
}

/// Escanea archivos Rust con `syn::visit::Visit` real en busca de placeholders, `#[ignore = "..."]`, `#[cfg(false)]` o tests mudos (`Decisión 54C`, `SLICE-EKO-V2LEB-07`).
pub fn scan_for_placeholders(root: &Path, strict_all_crates: bool) -> Vec<String> {
    enforces_here!("REQ-BIB-019", "DEC-54C", "biblias.md:L1135");
    let mut violations = Vec::new();
    let mut files_to_scan = vec![
        root.join("crates/editorial-core/src/bible_constants.rs"),
        root.join("crates/xtask/src/traceability.rs"),
        root.join("crates/xtask/src/traceability_ast_checks.rs"),
    ];

    if strict_all_crates {
        collect_rs_files(&root.join("crates"), &mut files_to_scan);
    }

    let forbidden_dummy_sig = concat!("let dummy_sig = [0", "u8; 64];");
    let forbidden_sim = concat!("Aquí simulamos ", "el avance del progreso óptico");

    for file in files_to_scan {
        if !file.exists() {
            continue;
        }
        let Ok(src) = fs::read_to_string(&file) else {
            continue;
        };
        let display_path = file.display().to_string();
        match syn::parse_file(&src) {
            Ok(parsed) => {
                let mut visitor = AntiPlaceholderVisitor {
                    file_path: &display_path,
                    violations: Vec::new(),
                };
                syn::visit::visit_file(&mut visitor, &parsed);
                violations.extend(visitor.violations);
            }
            Err(e) => {
                violations.push(format!("{}: syn parse error: {}", display_path, e));
            }
        }
        for (line_no, line) in src.lines().enumerate() {
            let code_part = line.split("//").next().unwrap_or("");
            if code_part.contains(forbidden_dummy_sig) || line.contains(forbidden_sim) {
                violations.push(format!(
                    "{}:{}: {}",
                    display_path,
                    line_no + 1,
                    line.trim()
                ));
            }
        }
    }
    violations
}

pub fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                collect_rs_files(&p, out);
            } else if p.extension().and_then(|e| e.to_str()) == Some("rs") {
                out.push(p);
            }
        }
    }
}

fn block_has_substantive_stmt(block: &syn::Block) -> bool {
    if block.stmts.is_empty() {
        return false;
    }
    block.stmts.iter().any(|stmt| match stmt {
        syn::Stmt::Local(local) => !matches!(local.pat, syn::Pat::Wild(_)),
        syn::Stmt::Expr(syn::Expr::Lit(_), _) => false,
        syn::Stmt::Expr(syn::Expr::Tuple(t), _) if t.elems.is_empty() => false,
        _ => true,
    })
}

fn expr_contains_assertion_or_call(expr: &syn::Expr) -> bool {
    match expr {
        syn::Expr::Macro(m) => m
            .mac
            .path
            .segments
            .last()
            .map(|s| {
                let id = s.ident.to_string();
                id.starts_with("assert") || id == "panic" || id == "unreachable"
            })
            .unwrap_or(false),
        syn::Expr::MethodCall(mc) => {
            let id = mc.method.to_string();
            id == "expect"
                || id == "unwrap"
                || id.starts_with("verify")
                || id.starts_with("audit")
                || expr_contains_assertion_or_call(&mc.receiver)
                || mc.args.iter().any(expr_contains_assertion_or_call)
        }
        syn::Expr::Call(c) => {
            let func_ok = if let syn::Expr::Path(ep) = &*c.func {
                ep.path
                    .segments
                    .last()
                    .map(|s| {
                        let id = s.ident.to_string();
                        id.starts_with("verify")
                            || id.starts_with("audit")
                            || id.starts_with("assert")
                            || id.starts_with("check")
                            || id.starts_with("test_")
                    })
                    .unwrap_or(false)
            } else {
                false
            };
            func_ok
                || expr_contains_assertion_or_call(&c.func)
                || c.args.iter().any(expr_contains_assertion_or_call)
        }
        syn::Expr::Block(b) => block_contains_assertion_or_verifier(&b.block),
        syn::Expr::ForLoop(fl) => block_contains_assertion_or_verifier(&fl.body),
        syn::Expr::While(w) => block_contains_assertion_or_verifier(&w.body),
        syn::Expr::Loop(l) => block_contains_assertion_or_verifier(&l.body),
        syn::Expr::If(iff) => {
            block_contains_assertion_or_verifier(&iff.then_branch)
                || iff
                    .else_branch
                    .as_ref()
                    .map(|(_, e)| expr_contains_assertion_or_call(e))
                    .unwrap_or(false)
        }
        syn::Expr::Match(m) => m
            .arms
            .iter()
            .any(|a| expr_contains_assertion_or_call(&a.body)),
        syn::Expr::Try(t) => expr_contains_assertion_or_call(&t.expr),
        _ => false,
    }
}

fn block_contains_assertion_or_verifier(block: &syn::Block) -> bool {
    block.stmts.iter().any(|stmt| match stmt {
        syn::Stmt::Macro(m) => m
            .mac
            .path
            .segments
            .last()
            .map(|s| {
                let id = s.ident.to_string();
                id.starts_with("assert") || id == "panic"
            })
            .unwrap_or(false),
        syn::Stmt::Local(loc) => loc
            .init
            .as_ref()
            .map(|ini| expr_contains_assertion_or_call(&ini.expr))
            .unwrap_or(false),
        syn::Stmt::Expr(e, _) => expr_contains_assertion_or_call(e),
        syn::Stmt::Item(_) => false,
    })
}

fn fn_item_matches_symbol(
    ident: &syn::Ident,
    attrs: &[syn::Attribute],
    block: &syn::Block,
    test_symbol: &str,
) -> bool {
    if ident != test_symbol || !block_has_substantive_stmt(block) {
        return false;
    }
    if test_symbol.starts_with("test_") {
        let has_test_attr = attrs.iter().any(|attr| {
            attr.path()
                .segments
                .last()
                .map(|seg| seg.ident == "test")
                .unwrap_or(false)
        });
        return has_test_attr && block_contains_assertion_or_verifier(block);
    }
    true
}

fn syn_items_contain_live_symbol(items: &[syn::Item], test_symbol: &str) -> bool {
    for item in items {
        match item {
            syn::Item::Fn(item_fn) => {
                if fn_item_matches_symbol(
                    &item_fn.sig.ident,
                    &item_fn.attrs,
                    &item_fn.block,
                    test_symbol,
                ) {
                    return true;
                }
            }
            syn::Item::Mod(item_mod) => {
                if let Some((_, sub_items)) = &item_mod.content
                    && syn_items_contain_live_symbol(sub_items, test_symbol)
                {
                    return true;
                }
            }
            syn::Item::Impl(item_impl) => {
                for impl_item in &item_impl.items {
                    if let syn::ImplItem::Fn(impl_fn) = impl_item
                        && fn_item_matches_symbol(
                            &impl_fn.sig.ident,
                            &impl_fn.attrs,
                            &impl_fn.block,
                            test_symbol,
                        )
                    {
                        return true;
                    }
                }
            }
            _ => {}
        }
    }
    false
}

pub fn verify_rust_ast_has_live_symbol(src: &str, test_symbol: &str) -> bool {
    let Ok(parsed) = syn::parse_file(src) else {
        return false;
    };
    syn_items_contain_live_symbol(&parsed.items, test_symbol)
}

pub fn strip_js_comments_and_strings(src: &str) -> String {
    let bytes = src.as_bytes();
    let mut out = String::with_capacity(src.len());
    let mut i = 0usize;
    let mut last_sig: u8 = b'(';
    let mut tpl_brace_stack: Vec<usize> = Vec::new();

    while i < bytes.len() {
        let b = bytes[i];
        if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
            i += 2;
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
            i += 2;
            while i + 1 < bytes.len() && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                if bytes[i] == b'\n' {
                    out.push('\n');
                }
                i += 1;
            }
            i = (i + 2).min(bytes.len());
            continue;
        }
        if b == b'/'
            && i + 1 < bytes.len()
            && bytes[i + 1] != b'/'
            && bytes[i + 1] != b'*'
            && matches!(
                last_sig,
                b'(' | b',' | b'=' | b':' | b'[' | b'!' | b'&' | b'|' | b'?'
                    | b'{' | b'}' | b';' | b'^' | b'~' | b'+' | b'-' | b'*'
                    | b'%' | b'<' | b'>'
            )
        {
            let mut j = i + 1;
            let mut in_char_class = false;
            let mut closed_regex = false;
            while j < bytes.len() && bytes[j] != b'\n' {
                if bytes[j] == b'\\' {
                    j = (j + 2).min(bytes.len());
                    continue;
                }
                if bytes[j] == b'[' {
                    in_char_class = true;
                } else if bytes[j] == b']' {
                    in_char_class = false;
                } else if bytes[j] == b'/' && !in_char_class {
                    closed_regex = true;
                    j += 1;
                    while j < bytes.len() && bytes[j].is_ascii_alphabetic() {
                        j += 1;
                    }
                    break;
                }
                j += 1;
            }
            if closed_regex {
                out.push(' ');
                last_sig = b'r';
                i = j;
                continue;
            }
        }
        if b == b'\'' || b == b'"' {
            let quote = b;
            out.push(' ');
            i += 1;
            while i < bytes.len() {
                if bytes[i] == b'\\' {
                    i = (i + 2).min(bytes.len());
                    continue;
                }
                if bytes[i] == b'\n' {
                    out.push('\n');
                }
                if bytes[i] == quote {
                    i += 1;
                    break;
                }
                i += 1;
            }
            out.push(' ');
            last_sig = b's';
            continue;
        }
        if b == b'`' {
            out.push(' ');
            i += 1;
            while i < bytes.len() {
                if bytes[i] == b'\\' {
                    i = (i + 2).min(bytes.len());
                    continue;
                }
                if bytes[i] == b'\n' {
                    out.push('\n');
                }
                if bytes[i] == b'$' && i + 1 < bytes.len() && bytes[i + 1] == b'{' {
                    tpl_brace_stack.push(0);
                    out.push(' ');
                    last_sig = b'{';
                    i += 2;
                    break;
                }
                if bytes[i] == b'`' {
                    i += 1;
                    last_sig = b's';
                    break;
                }
                i += 1;
            }
            out.push(' ');
            continue;
        }
        if b == b'{' {
            if let Some(depth) = tpl_brace_stack.last_mut() {
                *depth += 1;
            }
        } else if b == b'}' && let Some(depth) = tpl_brace_stack.last_mut() {
            if *depth == 0 {
                tpl_brace_stack.pop();
                i += 1;
                out.push(' ');
                while i < bytes.len() {
                    if bytes[i] == b'\\' {
                        i = (i + 2).min(bytes.len());
                        continue;
                    }
                    if bytes[i] == b'\n' {
                        out.push('\n');
                    }
                    if bytes[i] == b'$' && i + 1 < bytes.len() && bytes[i + 1] == b'{' {
                        tpl_brace_stack.push(0);
                        out.push(' ');
                        last_sig = b'{';
                        i += 2;
                        break;
                    }
                    if bytes[i] == b'`' {
                        i += 1;
                        last_sig = b's';
                        break;
                    }
                    i += 1;
                }
                out.push(' ');
                continue;
            } else {
                *depth -= 1;
            }
        }
        if b < 0x80 {
            out.push(b as char);
            if !b.is_ascii_whitespace() {
                last_sig = b;
            }
            i += 1;
        } else {
            let ch = src[i..].chars().next().unwrap_or(' ');
            out.push(' ');
            i += ch.len_utf8();
        }
    }
    out
}

pub fn js_identifier_present(code_no_strings: &str, ident: &str) -> bool {
    if ident.is_empty() {
        return false;
    }
    for (idx, _) in code_no_strings.match_indices(ident) {
        let prev_ok = idx == 0
            || !code_no_strings[..idx]
                .chars()
                .next_back()
                .map(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
                .unwrap_or(false);
        let end = idx + ident.len();
        let next_ok = end >= code_no_strings.len()
            || !code_no_strings[end..]
                .chars()
                .next()
                .map(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
                .unwrap_or(false);
        if prev_ok && next_ok {
            return true;
        }
    }
    false
}

#[derive(Debug, Default)]
pub struct JsTestAstNode {
    pub body_tokens: Vec<String>,
    pub has_assert_call: bool,
}

#[derive(Debug, Default)]
pub struct JsAstModule {
    pub exported_symbols: Vec<String>,
    pub test_nodes: Vec<JsTestAstNode>,
}

/// Analizador sintáctico de descenso recursivo `JsAstModule` sobre `.js`/`.test.mjs` (`SLICE-EKO-V2H-26`).
pub fn parse_js_ast_module(code_no_strings: &str) -> JsAstModule {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum JsTokKind {
        Ident,
        Punct,
    }
    let bytes = code_no_strings.as_bytes();
    let mut toks: Vec<(JsTokKind, String)> = Vec::new();
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if b.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if b.is_ascii_alphabetic() || b == b'_' || b == b'$' {
            let start = i;
            i += 1;
            while i < bytes.len()
                && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_' || bytes[i] == b'$')
            {
                i += 1;
            }
            toks.push((JsTokKind::Ident, code_no_strings[start..i].to_string()));
            continue;
        }
        if b.is_ascii_digit() {
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            continue;
        }
        toks.push((JsTokKind::Punct, (b as char).to_string()));
        i += 1;
    }

    let mut module = JsAstModule::default();
    let mut idx = 0usize;
    while idx < toks.len() {
        if toks[idx].0 == JsTokKind::Ident && toks[idx].1 == "export" {
            let mut k = idx + 1;
            if k < toks.len() && toks[k].1 == "async" {
                k += 1;
            }
            if k + 1 < toks.len()
                && matches!(toks[k].1.as_str(), "function" | "const" | "let" | "class")
                && toks[k + 1].0 == JsTokKind::Ident
            {
                module.exported_symbols.push(toks[k + 1].1.clone());
            } else if k < toks.len() && toks[k].1 == "{" {
                k += 1;
                while k < toks.len() && toks[k].1 != "}" {
                    if toks[k].0 == JsTokKind::Ident && toks[k].1 != "as" {
                        module.exported_symbols.push(toks[k].1.clone());
                    }
                    k += 1;
                }
            }
        }
        if toks[idx].0 == JsTokKind::Ident
            && toks[idx].1 == "test"
            && idx + 1 < toks.len()
            && toks[idx + 1].1 == "("
            && (idx == 0 || toks[idx - 1].1 != ".")
        {
            let mut p_depth = 1i32;
            let mut k = idx + 2;
            let mut body_tokens = Vec::new();
            let mut has_assert_call = false;
            while k < toks.len() && p_depth > 0 {
                if toks[k].1 == "(" {
                    p_depth += 1;
                } else if toks[k].1 == ")" {
                    p_depth -= 1;
                    if p_depth == 0 {
                        break;
                    }
                }
                if toks[k].0 == JsTokKind::Ident
                    && toks[k].1 == "assert"
                    && k + 1 < toks.len()
                    && (toks[k + 1].1 == "." || toks[k + 1].1 == "(")
                {
                    has_assert_call = true;
                }
                if toks[k].0 == JsTokKind::Ident {
                    body_tokens.push(toks[k].1.clone());
                }
                k += 1;
            }
            module.test_nodes.push(JsTestAstNode {
                body_tokens,
                has_assert_call,
            });
            idx = k + 1;
            continue;
        }
        idx += 1;
    }
    module
}

pub fn verify_js_structural_symbol_or_req(
    rel_target: &str,
    src: &str,
    test_symbol: &str,
    req_id: &str,
) -> bool {
    let stripped = strip_js_comments_and_strings(src);
    let ast = parse_js_ast_module(&stripped);
    if rel_target.ends_with(".test.mjs") {
        if !js_identifier_present(&stripped, "test") || !js_identifier_present(&stripped, "assert")
        {
            return false;
        }
        let stem = Path::new(rel_target)
            .file_stem()
            .and_then(|s| s.to_str())
            .and_then(|s| s.strip_suffix(".test"))
            .unwrap_or("");
        if test_symbol == stem {
            let live_assert_tests = ast.test_nodes.iter().filter(|t| t.has_assert_call).count();
            return src.contains(&format!("@req[{}]", req_id)) && live_assert_tests >= 3;
        }
        return ast
            .test_nodes
            .iter()
            .any(|t| t.has_assert_call && t.body_tokens.iter().any(|id| id == test_symbol));
    }
    let has_esm_export = !ast.exported_symbols.is_empty();
    let has_spec_anchor = src.contains(&format!("@ekovoz-spec[{}", req_id))
        || src.contains(&format!("@req[{}]", req_id));
    has_esm_export && has_spec_anchor
}

/// Resuelve el rango exacto 1-indexado `(start_line, end_line)` de un símbolo sustantivo en el AST de Rust (`SLICE-V2D-15`).
pub fn resolve_rust_ast_live_symbol_span(src: &str, test_symbol: &str) -> Option<(usize, usize)> {
    if !verify_rust_ast_has_live_symbol(src, test_symbol) {
        return None;
    }
    let lines: Vec<&str> = src.lines().collect();
    let needle = format!("fn {}", test_symbol);
    for (idx, line) in lines.iter().enumerate() {
        let code_part = line.split("//").next().unwrap_or("");
        if let Some(pos) = code_part.find(&needle) {
            let after = code_part[pos + needle.len()..].chars().next();
            if matches!(after, Some('(' | '<' | ' ' | '\t') | None) {
                let start_line = idx + 1;
                let mut brace_depth: i32 = 0;
                let mut opened = false;
                for (j, scan_line) in lines.iter().enumerate().skip(idx) {
                    let clean = scan_line.split("//").next().unwrap_or("");
                    for ch in clean.chars() {
                        if ch == '{' {
                            brace_depth += 1;
                            opened = true;
                        } else if ch == '}' && opened {
                            brace_depth -= 1;
                            if brace_depth <= 0 {
                                return Some((start_line, j + 1));
                            }
                        }
                    }
                }
                return Some((start_line, start_line));
            }
        }
    }
    None
}

/// Guardias AST Anti-Goodhart (`D13-V2K+`, `SLICE-EKO-V2K-28`):
/// 1) Prohíbe encadenar `.is_ok()` sobre verificadores semánticos P8 en producción.
/// 2) Prohíbe regresiones en `offline_mesh.js` / `workshop_overlay_store.js` / `cascade_l1_l5.js`
///    (tautologías `expectedCrc` o bypasses de aprobación/firma).
pub fn scan_anti_goodhart_invariants(root: &Path) -> Vec<String> {
    let mut violations = Vec::new();
    let mut inv_files = Vec::new();
    collect_rs_files(&root.join("crates/xtask/src/invariants"), &mut inv_files);

    let p8_callees = [
        concat!("verify_bipartite_agent_patient_", "stack_p8("),
        concat!("verify_lock_p8_two_stage_agent_patient_", "macula("),
    ];
    struct AntiGoodhartP8Visitor<'a> {
        file_display: String,
        p8_callees: &'a [&'a str],
        violations: Vec<String>,
    }
    impl<'a> AntiGoodhartP8Visitor<'a> {
        fn is_cfg_test(attrs: &[syn::Attribute]) -> bool {
            attrs.iter().any(|attr| {
                let is_cfg = attr
                    .path()
                    .segments
                    .last()
                    .map(|s| s.ident == "cfg")
                    .unwrap_or(false);
                if !is_cfg {
                    return false;
                }
                if let syn::Meta::List(ml) = &attr.meta {
                    ml.tokens
                        .to_string()
                        .chars()
                        .filter(|c| !c.is_whitespace())
                        .collect::<String>()
                        .contains("test")
                } else {
                    false
                }
            })
        }
    }
    impl<'ast, 'a> syn::visit::Visit<'ast> for AntiGoodhartP8Visitor<'a> {
        fn visit_item_mod(&mut self, item_mod: &'ast syn::ItemMod) {
            if Self::is_cfg_test(&item_mod.attrs) {
                return;
            }
            syn::visit::visit_item_mod(self, item_mod);
        }
        fn visit_item_fn(&mut self, item_fn: &'ast syn::ItemFn) {
            if AntiPlaceholderVisitor::has_test_attr(&item_fn.attrs)
                || Self::is_cfg_test(&item_fn.attrs)
            {
                return;
            }
            syn::visit::visit_item_fn(self, item_fn);
        }
        fn visit_expr_method_call(&mut self, mc: &'ast syn::ExprMethodCall) {
            if mc.method == "is_ok"
                && let syn::Expr::Call(call) = &*mc.receiver
                && let syn::Expr::Path(ep) = &*call.func
                && let Some(seg) = ep.path.segments.last()
            {
                let ident = seg.ident.to_string();
                if self
                    .p8_callees
                    .iter()
                    .any(|c| c.trim_end_matches('(') == ident)
                {
                    self.violations.push(format!(
                        "Anti-Goodhart P8 violation in {}: silent .is_ok() swallowing on {}",
                        self.file_display, ident
                    ));
                }
            }
            syn::visit::visit_expr_method_call(self, mc);
        }
    }

    for file in inv_files {
        let Ok(src) = fs::read_to_string(&file) else {
            continue;
        };
        if let Ok(parsed) = syn::parse_file(&src) {
            let mut visitor = AntiGoodhartP8Visitor {
                file_display: file.display().to_string(),
                p8_callees: &p8_callees,
                violations: Vec::new(),
            };
            syn::visit::visit_file(&mut visitor, &parsed);
            violations.extend(visitor.violations);
        }
    }

    let inbox_client_js = root.join("web/mostrador/workshop_inbox_client.js");
    if let Ok(src) = fs::read_to_string(&inbox_client_js) {
        let stripped = strip_js_comments_and_strings(&src);
        let compact: String = stripped.chars().filter(|c| !c.is_whitespace()).collect();
        if compact.contains("localStorage") || compact.contains("indexedDB") {
            violations.push(format!(
                "Anti-Goodhart Privacy violation (D3-WSH1) in {}: persistent storage API forbidden for anonymous workshop tray",
                inbox_client_js.display()
            ));
        }
    }

    let offline_js = root.join("web/mostrador/offline_mesh.js");
    if let Ok(src) = fs::read_to_string(&offline_js) {
        let stripped = strip_js_comments_and_strings(&src);
        let compact: String = stripped.chars().filter(|c| !c.is_whitespace()).collect();
        let bad_sig_fallback = concat!("sigTarget", "=manifestEntry.", "signingMessage");
        let bad_crc_tautology = concat!("expectedCrc=", "computedCrc");
        let bad_crc_tautology2 = concat!("expectedCrc=", "computeEcoPackCrc32Hex");
        let bad_crc_hardcoded_true = concat!("crc32Verified:", "true");
        if compact.contains(bad_sig_fallback)
            || compact.contains(bad_crc_tautology)
            || compact.contains(bad_crc_tautology2)
            || compact.contains(bad_crc_hardcoded_true)
        {
            violations.push(format!(
                "Anti-Goodhart Crypto violation in {}: forbidden manifest fallback or expectedCrc tautology",
                offline_js.display()
            ));
        }
    }

    violations
}
