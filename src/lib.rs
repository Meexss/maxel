pub mod ast;
pub mod checker;
pub mod codegen;
pub mod lexer;
pub mod parser;

use std::sync::Mutex;
use ast::{Diagnostic, json_escape};

static LAST_RESULT: Mutex<Vec<u8>> = Mutex::new(Vec::new());

pub fn check_source_json(src: &str) -> (bool, String) {
    let diags: Vec<Diagnostic> = match lexer::tokenize(src) {
        Err(e) => vec![Diagnostic {
            severity: "error",
            rule: "lex-error".into(),
            message: e.message,
            line: e.span.line,
            col: e.span.col,
            fix_hint: e.fix_hint,
        }],
        Ok(tokens) => match parser::Parser::new(tokens).parse_program() {
            Err(e) => vec![Diagnostic {
                severity: "error",
                rule: "parse-error".into(),
                message: e.message,
                line: e.span.line,
                col: e.span.col,
                fix_hint: e.fix_hint,
            }],
            Ok(prog) => checker::check_program(&prog),
        },
    };
    let has_err = diags.iter().any(|d| d.severity == "error");
    let items: Vec<String> = diags
        .iter()
        .map(|d| {
            format!(
                "{{\"severity\":\"{}\",\"rule\":\"{}\",\"line\":{},\"col\":{},\"message\":\"{}\",\"fix_hint\":\"{}\"}}",
                d.severity,
                json_escape(&d.rule),
                d.line,
                d.col,
                json_escape(&d.message),
                json_escape(&d.fix_hint)
            )
        })
        .collect();
    (!has_err, format!("{{\"ok\":{},\"diagnostics\":[{}]}}", !has_err, items.join(",")))
}

fn set_result(bytes: Vec<u8>) {
    if let Ok(mut guard) = LAST_RESULT.lock() {
        *guard = bytes;
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn maxel_alloc(len: usize) -> *mut u8 {
    let mut buf = Vec::<u8>::with_capacity(len);
    let ptr = buf.as_mut_ptr();
    std::mem::forget(buf);
    ptr
}

#[unsafe(no_mangle)]
pub extern "C" fn maxel_free(ptr: *mut u8, len: usize) {
    if !ptr.is_null() {
        unsafe {
            let _ = Vec::from_raw_parts(ptr, 0, len);
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn maxel_result_ptr() -> *const u8 {
    LAST_RESULT.lock().map(|g| g.as_ptr()).unwrap_or(std::ptr::null())
}

#[unsafe(no_mangle)]
pub extern "C" fn maxel_result_len() -> usize {
    LAST_RESULT.lock().map(|g| g.len()).unwrap_or(0)
}

/// Validates a UTF-8 `.maxel` source string using the real Rust compiler.
/// Returns `0` when valid (no errors), `1` when errors were found.
#[unsafe(no_mangle)]
pub extern "C" fn maxel_check_json(ptr: *const u8, len: usize) -> i32 {
    if ptr.is_null() {
        set_result(br#"{"ok":false,"diagnostics":[{"severity":"error","rule":"null-ptr","line":1,"col":1,"message":"Null source pointer","fix_hint":""}]}"#.to_vec());
        return 1;
    }
    let slice = unsafe { std::slice::from_raw_parts(ptr, len) };
    let src = match std::str::from_utf8(slice) {
        Ok(s) => s,
        Err(_) => {
            set_result(br#"{"ok":false,"diagnostics":[{"severity":"error","rule":"utf8-error","line":1,"col":1,"message":"Source is not valid UTF-8","fix_hint":""}]}"#.to_vec());
            return 1;
        }
    };
    let (ok, json) = check_source_json(src);
    set_result(json.into_bytes());
    if ok { 0 } else { 1 }
}
