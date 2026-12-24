use crate::lexer::Span;

#[derive(Debug, Clone)]
pub struct Diagnostic {
    pub severity: &'static str, // "error" | "warning"
    pub rule: String,
    pub message: String,
    pub line: usize,
    pub col: usize,
    pub fix_hint: String,
}

#[derive(Debug, Clone)]
pub struct UseDecl {
    pub source: String,
    pub props: Vec<Prop>,
    pub _span: Span,
}

#[derive(Debug, Clone)]
pub struct ComponentDef {
    pub name: String,
    pub params: Vec<String>,
    pub body: Vec<Node>,
    pub _span: Span,
}

#[derive(Debug, Clone)]
pub struct Program {
    pub uses: Vec<UseDecl>,
    pub meta: Vec<Prop>,
    pub theme: Vec<Prop>,
    pub analytics: Vec<Prop>,
    pub components: Vec<ComponentDef>,
    pub pages: Vec<Page>,
}

#[derive(Debug, Clone)]
pub struct FetchDecl {
    pub name: String,
    pub url: String,
    pub limit: Option<usize>,
    pub method: String,
    pub headers: Vec<Prop>,
    pub query: Vec<Prop>,
    pub timeout_ms: Option<u64>,
    pub cache: bool,
    pub _span: Span,
}

#[derive(Debug, Clone)]
pub struct ApiDecl {
    pub name: String,
    pub url: String,
    pub method: String,
    pub headers: Vec<Prop>,
    pub timeout_ms: Option<u64>,
    pub retries: u32,
    pub _span: Span,
}

#[derive(Debug, Clone)]
pub struct Page {
    pub route: String,
    pub props: Vec<Prop>,
    pub states: Vec<StateDecl>,
    pub fetches: Vec<FetchDecl>,
    pub apis: Vec<ApiDecl>,
    pub nodes: Vec<Node>,
    pub _span: Span,
}

#[derive(Debug, Clone)]
pub struct StateDecl {
    pub name: String,
    pub init: Expr,
    pub persist: bool,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct Node {
    pub kind: String,
    pub label: Option<String>,
    pub props: Vec<Prop>,
    pub on_click: Vec<Stmt>,
    pub on_submit: Vec<Stmt>,
    pub on_success: Vec<Stmt>,
    pub on_error: Vec<Stmt>,
    pub on_close: Vec<Stmt>,
    pub children: Vec<Node>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct Prop {
    pub name: String,
    pub value: Expr,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct Stmt {
    pub target: String,
    pub op: StmtOp,
    pub value: Expr,
    pub span: Span,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StmtOp {
    Assign,
    AddAssign,
    SubAssign,
    Push,
    Remove,
    Pop,
}

#[derive(Debug, Clone)]
pub enum Expr {
    Str(String),
    Color(String),
    Number(f64, String),
    Bool(bool),
    Ident(String),
    Member(String, String), // e.g. theme.accent, scroll.progress
    Range(f64, f64),        // e.g. 36..64
    Tuple(Vec<Expr>),       // e.g. (14, 24) or (0, 0.4, 3.2)
    List(Vec<Expr>),        // e.g. "Inter", "Segoe UI", sans-serif
    Call(String, Vec<Prop>), // e.g. spring(stiffness: 320, damping: 22)
    Object(Vec<Prop>),      // e.g. { scale: 1.04 }
    UnaryNeg(Box<Expr>),
    UnaryNot(Box<Expr>),
    Binary(BinOp, Box<Expr>, Box<Expr>),
    Ternary {
        cond: Box<Expr>,
        then_expr: Box<Expr>,
        else_expr: Box<Expr>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Eq,
    Neq,
    Lt,
    Gt,
    LtEq,
    GtEq,
    And,
    Or,
}

pub fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

pub fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
