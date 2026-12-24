use crate::ast::*;
use crate::lexer::{Span, Token, TokenKind};

#[derive(Debug, Clone)]
pub struct ParseError {
    pub message: String,
    pub span: Span,
    pub fix_hint: String,
}

type PageBodyResult = Result<(Vec<StateDecl>, Vec<FetchDecl>, Vec<ApiDecl>, Vec<Node>), ParseError>;

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.pos.min(self.tokens.len() - 1)]
    }

    fn peek_at(&self, offset: usize) -> &Token {
        &self.tokens[(self.pos + offset).min(self.tokens.len() - 1)]
    }

    fn bump(&mut self) -> Token {
        let t = self.tokens[self.pos.min(self.tokens.len() - 1)].clone();
        if self.pos + 1 < self.tokens.len() {
            self.pos += 1;
        }
        t
    }

    fn eat_comma(&mut self) {
        if matches!(self.peek().kind, TokenKind::Comma) {
            self.bump();
        }
    }

    fn expect(&mut self, expected: &TokenKind, hint: &str) -> Result<Token, ParseError> {
        if std::mem::discriminant(&self.peek().kind) == std::mem::discriminant(expected) {
            Ok(self.bump())
        } else {
            let t = self.peek().clone();
            Err(ParseError {
                message: format!("Expected {:?}, found {:?}", expected, t.kind),
                span: t.span,
                fix_hint: hint.into(),
            })
        }
    }

    fn expect_ident(&mut self, hint: &str) -> Result<(String, Span), ParseError> {
        let t = self.bump();
        match t.kind {
            TokenKind::Ident(s) => Ok((s, t.span)),
            other => Err(ParseError {
                message: format!("Expected identifier, found {:?}", other),
                span: t.span,
                fix_hint: hint.into(),
            }),
        }
    }

    pub fn parse_program(&mut self) -> Result<Program, ParseError> {
        let mut uses = Vec::new();
        let mut meta = Vec::new();
        let mut theme = Vec::new();
        let mut analytics = Vec::new();
        let mut components = Vec::new();
        let mut pages = Vec::new();

        while !matches!(self.peek().kind, TokenKind::Eof) {
            let (kw, span) = self.expect_ident("Expected top-level block: `use`, `meta`, `theme`, `analytics`, `component`, or `page`.")?;
            match kw.as_str() {
                "use" => {
                    let source = match self.bump().kind {
                        TokenKind::Str(s) => s,
                        TokenKind::Ident(s) => s,
                        other => {
                            return Err(ParseError {
                                message: format!("Expected library name or URL string after `use`, found {:?}", other),
                                span,
                                fix_hint: "Write `use \"bootstrap\"` or `use \"https://...\"`.".into(),
                            });
                        }
                    };
                    let props = if matches!(self.peek().kind, TokenKind::LParen) {
                        self.bump();
                        let ps = self.parse_prop_block(TokenKind::RParen)?;
                        self.expect(&TokenKind::RParen, "Close `use` options with `)`.")?;
                        ps
                    } else {
                        Vec::new()
                    };
                    uses.push(UseDecl { source, props, _span: span });
                }
                "meta" => {
                    self.expect(&TokenKind::LBrace, "Open `meta { ... }` block with `{`.")?;
                    meta.extend(self.parse_prop_block(TokenKind::RBrace)?);
                    self.expect(&TokenKind::RBrace, "Close `meta` block with `}`.")?;
                }
                "theme" => {
                    self.expect(&TokenKind::LBrace, "Open `theme { ... }` block with `{`.")?;
                    theme.extend(self.parse_prop_block(TokenKind::RBrace)?);
                    self.expect(&TokenKind::RBrace, "Close `theme` block with `}`.")?;
                }
                "analytics" => {
                    self.expect(&TokenKind::LBrace, "Open `analytics { ... }` block with `{`.")?;
                    analytics.extend(self.parse_prop_block(TokenKind::RBrace)?);
                    self.expect(&TokenKind::RBrace, "Close `analytics` block with `}`.")?;
                }
                "component" => {
                    let (cname, _) = self.expect_ident("Provide a component name, e.g. `component StatCard(label, value) { ... }`.")?;
                    let mut params = Vec::new();
                    if matches!(self.peek().kind, TokenKind::LParen) {
                        self.bump();
                        while !matches!(self.peek().kind, TokenKind::RParen | TokenKind::Eof) {
                            let (pn, _) = self.expect_ident("Expected parameter name inside component signature.")?;
                            params.push(pn);
                            self.eat_comma();
                        }
                        self.expect(&TokenKind::RParen, "Close component parameters with `)`.")?;
                    }
                    self.expect(&TokenKind::LBrace, "Open component body with `{`.")?;
                    let mut body = Vec::new();
                    while !matches!(self.peek().kind, TokenKind::RBrace | TokenKind::Eof) {
                        self.parse_node_or_if_into(&mut body)?;
                    }
                    self.expect(&TokenKind::RBrace, "Close component body with `}`.")?;
                    components.push(ComponentDef { name: cname, params, body, _span: span });
                }
                "page" => {
                    let route = match self.bump().kind {
                        TokenKind::Str(s) => s,
                        other => {
                            return Err(ParseError {
                                message: format!("Expected page route string like \"/\", found {:?}", other),
                                span,
                                fix_hint: "Write `page \"/\" { ... }`.".into(),
                            });
                        }
                    };
                    let props = if matches!(self.peek().kind, TokenKind::LParen) {
                        self.bump();
                        let ps = self.parse_prop_block(TokenKind::RParen)?;
                        self.expect(&TokenKind::RParen, "Close page props with `)`.")?;
                        ps
                    } else {
                        Vec::new()
                    };
                    self.expect(&TokenKind::LBrace, "Open `page` block with `{`.")?;
                    let (states, fetches, apis, nodes) = self.parse_page_body()?;
                    self.expect(&TokenKind::RBrace, "Close `page` block with `}`.")?;
                    pages.push(Page { route, props, states, fetches, apis, nodes, _span: span });
                }
                other => {
                    return Err(ParseError {
                        message: format!("Unknown top-level block `{other}`"),
                        span,
                        fix_hint: "Top-level blocks must be `use`, `meta`, `theme`, `analytics`, `component`, or `page`.".into(),
                    });
                }
            }
        }

        let mut prog = Program { uses, meta, theme, analytics, components, pages };
        expand_components(&mut prog);
        Ok(prog)
    }

    fn parse_prop_block(&mut self, closing: TokenKind) -> Result<Vec<Prop>, ParseError> {
        let mut props = Vec::new();
        while std::mem::discriminant(&self.peek().kind) != std::mem::discriminant(&closing)
            && !matches!(self.peek().kind, TokenKind::Eof)
        {
            let (name, span) = match &self.peek().kind {
                TokenKind::Str(s) => {
                    let s = s.clone();
                    let sp = self.bump().span;
                    (s, sp)
                }
                _ => self.expect_ident("Expected property name before `:`.")?,
            };
            self.expect(&TokenKind::Colon, "Separate property name and value with `:`.")?;
            let value = self.parse_prop_value(&closing)?;
            props.push(Prop { name, value, span });
            self.eat_comma();
        }
        Ok(props)
    }

    /// Parses a property value; allows comma-separated font lists like `"Inter", "Segoe UI", sans-serif`
    /// only when inside a `{ ... }` block (not inside `(prop: val, prop2: val2)`).
    fn parse_prop_value(&mut self, closing: &TokenKind) -> Result<Expr, ParseError> {
        let first = self.parse_expr()?;
        if matches!(closing, TokenKind::RBrace)
            && matches!(self.peek().kind, TokenKind::Comma)
            && !matches!(self.peek_at(2).kind, TokenKind::Colon)
        {
            let mut items = vec![first];
            while matches!(self.peek().kind, TokenKind::Comma)
                && !matches!(self.peek_at(2).kind, TokenKind::Colon)
                && !matches!(self.peek_at(1).kind, TokenKind::RBrace | TokenKind::Eof)
            {
                self.bump();
                items.push(self.parse_expr()?);
            }
            return Ok(Expr::List(items));
        }
        Ok(first)
    }

    fn parse_page_body(&mut self) -> PageBodyResult {
        let mut states = Vec::new();
        let mut fetches = Vec::new();
        let mut apis = Vec::new();
        let mut nodes = Vec::new();
        while !matches!(self.peek().kind, TokenKind::RBrace | TokenKind::Eof) {
            if matches!(&self.peek().kind, TokenKind::Ident(s) if s == "state") {
                let st_tok = self.bump();
                let (name, _) = self.expect_ident("Provide a state variable name, e.g. `state spins = 0`.")?;
                self.expect(&TokenKind::Eq, "Initialize state with `=`, e.g. `state count = 0`.")?;
                let init = self.parse_expr()?;
                let persist = if matches!(&self.peek().kind, TokenKind::Ident(s) if s == "persist") {
                    self.bump();
                    true
                } else {
                    false
                };
                states.push(StateDecl { name, init, persist, span: st_tok.span });
            } else if matches!(&self.peek().kind, TokenKind::Ident(s) if s == "fetch") {
                let f_tok = self.bump();
                let (name, _) = self.expect_ident("Provide a data variable name after `fetch`, e.g. `fetch users from \"assets/users.json\"`.")?;
                let (from_kw, _) = self.expect_ident("Expected `from` after fetch variable name.")?;
                if from_kw != "from" {
                    return Err(ParseError {
                        message: format!("Expected `from`, found `{from_kw}`"),
                        span: f_tok.span,
                        fix_hint: "Write `fetch users from \"assets/users.json\"`.".into(),
                    });
                }
                let url = match self.bump().kind {
                    TokenKind::Str(s) => s,
                    other => {
                        return Err(ParseError {
                            message: format!("Expected URL string after `from`, found {:?}", other),
                            span: f_tok.span,
                            fix_hint: "Write `fetch users from \"https://...\"` or `\"assets/users.json\"`.".into(),
                        });
                    }
                };
                let mut limit = None;
                let mut method = "GET".to_string();
                let mut headers = Vec::new();
                let mut query = Vec::new();
                let mut timeout_ms = None;
                let mut cache = false;
                if matches!(self.peek().kind, TokenKind::LParen) {
                    self.bump();
                    let ps = self.parse_prop_block(TokenKind::RParen)?;
                    self.expect(&TokenKind::RParen, "Close `fetch` options with `)`.")?;
                    for p in ps {
                        match p.name.as_str() {
                            "limit" => if let Expr::Number(n, _) = p.value { limit = Some(n.max(1.0) as usize); },
                            "method" => match p.value {
                                Expr::Str(s) | Expr::Ident(s) => method = s.to_uppercase(),
                                _ => {}
                            },
                            "headers" => if let Expr::Object(hs) = p.value { headers = hs; },
                            "query" => if let Expr::Object(qs) = p.value { query = qs; },
                            "timeout" => if let Expr::Number(n, _) = p.value { timeout_ms = Some(n.max(100.0) as u64); },
                            "cache" => if let Expr::Bool(b) = p.value { cache = b; },
                            _ => {}
                        }
                    }
                }
                fetches.push(FetchDecl { name, url, limit, method, headers, query, timeout_ms, cache, _span: f_tok.span });
            } else if matches!(&self.peek().kind, TokenKind::Ident(s) if s == "api") {
                let a_tok = self.bump();
                let (name, _) = self.expect_ident("Provide a name after `api`, e.g. `api sendLead \"https://...\"`.")?;
                let url = match self.bump().kind {
                    TokenKind::Str(s) => s,
                    other => {
                        return Err(ParseError {
                            message: format!("Expected endpoint URL string after `api {name}`, found {:?}", other),
                            span: a_tok.span,
                            fix_hint: "Write `api sendLead \"https://api.example.com/leads\" (method: \"POST\")`.".into(),
                        });
                    }
                };
                let mut method = "POST".to_string();
                let mut headers = Vec::new();
                let mut timeout_ms = Some(10000u64);
                let mut retries = 0u32;
                if matches!(self.peek().kind, TokenKind::LParen) {
                    self.bump();
                    let ps = self.parse_prop_block(TokenKind::RParen)?;
                    self.expect(&TokenKind::RParen, "Close `api` options with `)`.")?;
                    for p in ps {
                        match p.name.as_str() {
                            "method" => match p.value {
                                Expr::Str(s) | Expr::Ident(s) => method = s.to_uppercase(),
                                _ => {}
                            },
                            "headers" => if let Expr::Object(hs) = p.value { headers = hs; },
                            "timeout" => if let Expr::Number(n, _) = p.value { timeout_ms = Some(n.max(100.0) as u64); },
                            "retries" => if let Expr::Number(n, _) = p.value { retries = n.clamp(0.0, 5.0) as u32; },
                            _ => {}
                        }
                    }
                }
                apis.push(ApiDecl { name, url, method, headers, timeout_ms, retries, _span: a_tok.span });
            } else {
                self.parse_node_or_if_into(&mut nodes)?;
            }
        }
        Ok((states, fetches, apis, nodes))
    }

    fn parse_node_or_if_into(&mut self, out: &mut Vec<Node>) -> Result<(), ParseError> {
        if matches!(&self.peek().kind, TokenKind::Ident(s) if s == "if") {
            let if_tok = self.bump();
            let cond = self.parse_expr()?;
            self.expect(&TokenKind::LBrace, "Open `if` block with `{`.")?;
            let mut then_nodes = Vec::new();
            while !matches!(self.peek().kind, TokenKind::RBrace | TokenKind::Eof) {
                self.parse_node_or_if_into(&mut then_nodes)?;
            }
            self.expect(&TokenKind::RBrace, "Close `if` block with `}`.")?;
            out.push(Node {
                kind: "if".into(),
                label: None,
                props: vec![Prop { name: "show".into(), value: cond.clone(), span: if_tok.span }],
                on_click: Vec::new(),
                on_submit: Vec::new(),
                on_success: Vec::new(),
                on_error: Vec::new(),
                on_close: Vec::new(),
                children: then_nodes,
                span: if_tok.span,
            });
            if matches!(&self.peek().kind, TokenKind::Ident(s) if s == "else") {
                let else_tok = self.bump();
                self.expect(&TokenKind::LBrace, "Open `else` block with `{`.")?;
                let mut else_nodes = Vec::new();
                while !matches!(self.peek().kind, TokenKind::RBrace | TokenKind::Eof) {
                    self.parse_node_or_if_into(&mut else_nodes)?;
                }
                self.expect(&TokenKind::RBrace, "Close `else` block with `}`.")?;
                out.push(Node {
                    kind: "if".into(),
                    label: None,
                    props: vec![Prop { name: "show".into(), value: Expr::UnaryNot(Box::new(cond)), span: else_tok.span }],
                    on_click: Vec::new(),
                    on_submit: Vec::new(),
                    on_success: Vec::new(),
                    on_error: Vec::new(),
                    on_close: Vec::new(),
                    children: else_nodes,
                    span: else_tok.span,
                });
            }
            return Ok(());
        }
        out.push(self.parse_node()?);
        Ok(())
    }

    fn parse_node(&mut self) -> Result<Node, ParseError> {
        let (mut kind, span) = self.expect_ident("Expected a node name such as `section`, `row`, `heading`, `button`, or `stage`.")?;
        // Support dotted node names like `light.studio`
        if matches!(self.peek().kind, TokenKind::Dot) {
            self.bump();
            let (sub, _) = self.expect_ident("Expected node subtype after `.`.")?;
            kind.push('.');
            kind.push_str(&sub);
        }

        // Optional string label, bare section name, or percentage keyframe (e.g. `at 50%`)
        let label = match &self.peek().kind {
            TokenKind::Str(s) => {
                let s = s.clone();
                self.bump();
                Some(s)
            }
            TokenKind::Ident(s) => {
                let s = s.clone();
                self.bump();
                Some(s)
            }
            TokenKind::Number(n, u) if kind == "at" => {
                let s = format!("{}{}", n, u);
                self.bump();
                Some(s)
            }
            _ => None,
        };

        let mut props = Vec::new();
        let mut on_click = Vec::new();
        let mut on_submit = Vec::new();
        let mut on_success = Vec::new();
        let mut on_error = Vec::new();
        let mut on_close = Vec::new();

        // Optional `each item in users { ... }` / `for item in users { ... }`
        if (kind == "for" || kind == "each") && matches!(&self.peek().kind, TokenKind::Ident(s) if s == "in") {
            self.bump();
            let (src_name, src_span) = self.expect_ident("Expected list/fetch name after `in`.")?;
            props.push(Prop { name: "in".into(), value: Expr::Ident(src_name), span: src_span });
        }

        // Optional `( prop: expr, ..., on click { ... } )` — or bare row values for `tr ("a", "b", ...)`
        if matches!(self.peek().kind, TokenKind::LParen) {
            self.bump();
            if kind == "tr" {
                let mut idx = 0usize;
                while !matches!(self.peek().kind, TokenKind::RParen | TokenKind::Eof) {
                    let tspan = self.peek().span;
                    let val = self.parse_expr()?;
                    props.push(Prop { name: idx.to_string(), value: val, span: tspan });
                    idx += 1;
                    self.eat_comma();
                }
            } else {
                while !matches!(self.peek().kind, TokenKind::RParen | TokenKind::Eof) {
                    if matches!(&self.peek().kind, TokenKind::Ident(s) if s == "on") {
                        self.bump();
                        let (ev, ev_span) = self.expect_ident("Expected event name after `on`, e.g. `on click { ... }`, `on submit { ... }`, `on success { ... }`, `on error { ... }`, or `on close { ... }`.")?;
                        if !matches!(ev.as_str(), "click" | "select" | "submit" | "success" | "error" | "close") {
                            return Err(ParseError {
                                message: format!("Unsupported event `{ev}`"),
                                span: ev_span,
                                fix_hint: "Use `on click`, `on submit`, `on success`, `on error`, or `on close`.".into(),
                            });
                        }
                        self.expect(&TokenKind::LBrace, "Open event handler with `{`.")?;
                        let stmts = self.parse_stmts()?;
                        match ev.as_str() {
                            "click" | "select" => on_click.extend(stmts),
                            "submit" => on_submit.extend(stmts),
                            "success" => on_success.extend(stmts),
                            "error" => on_error.extend(stmts),
                            _ => on_close.extend(stmts),
                        }
                        self.expect(&TokenKind::RBrace, "Close event handler with `}`.")?;
                        self.eat_comma();
                    } else {
                        let (pname, pspan) = self.expect_ident("Expected property name inside `(...)`.")?;
                        self.expect(&TokenKind::Colon, "Separate property name and value with `:`.")?;
                        let pvalue = self.parse_expr()?;
                        props.push(Prop { name: pname, value: pvalue, span: pspan });
                        self.eat_comma();
                    }
                }
            }
            self.expect(&TokenKind::RParen, "Close node properties with `)`.")?;
        }

        // Optional `{ children... }` (or `{ prop: val }` for `post { ... }`)
        let mut children = Vec::new();
        if matches!(self.peek().kind, TokenKind::LBrace) {
            self.bump();
            if kind == "post" {
                props.extend(self.parse_prop_block(TokenKind::RBrace)?);
            } else {
                while !matches!(self.peek().kind, TokenKind::RBrace | TokenKind::Eof) {
                    self.parse_node_or_if_into(&mut children)?;
                }
            }
            self.expect(&TokenKind::RBrace, "Close node block with `}`.")?;
        }

        Ok(Node { kind, label, props, on_click, on_submit, on_success, on_error, on_close, children, span })
    }

    fn parse_stmts(&mut self) -> Result<Vec<Stmt>, ParseError> {
        let mut stmts = Vec::new();
        while !matches!(self.peek().kind, TokenKind::RBrace | TokenKind::Eof) {
            let (target, span) = self.expect_ident("Expected state variable name in event handler.")?;
            // Support list mutations: `items.push(expr)`, `items.remove(idx)`, `items.pop()`
            if matches!(self.peek().kind, TokenKind::Dot) {
                self.bump();
                let (method, mspan) = self.expect_ident("Expected list method (`push`, `remove`, or `pop`).")?;
                self.expect(&TokenKind::LParen, "Expected `(` after list method name.")?;
                let (op, value) = match method.as_str() {
                    "push" => {
                        let expr = self.parse_expr()?;
                        (StmtOp::Push, expr)
                    }
                    "remove" => {
                        let expr = self.parse_expr()?;
                        (StmtOp::Remove, expr)
                    }
                    "pop" => (StmtOp::Pop, Expr::Number(0.0, String::new())),
                    other => {
                        return Err(ParseError {
                            message: format!("Unknown list method `{other}`."),
                            span: mspan,
                            fix_hint: "Use `items.push(value)`, `items.remove(index)`, or `items.pop()`.".into(),
                        });
                    }
                };
                self.expect(&TokenKind::RParen, "Expected `)` after list method arguments.")?;
                stmts.push(Stmt { target, op, value, span });
                continue;
            }
            let op = match self.bump().kind {
                TokenKind::Eq => StmtOp::Assign,
                TokenKind::PlusEq => StmtOp::AddAssign,
                TokenKind::MinusEq => StmtOp::SubAssign,
                other => {
                    return Err(ParseError {
                        message: format!("Expected `=`, `+=`, `-=`, or `.push/.remove/.pop`, found {:?}", other),
                        span,
                        fix_hint: "Update state using `spins += 1`, `active = !active`, or `items.push(text)`.".into(),
                    });
                }
            };
            let value = self.parse_expr()?;
            stmts.push(Stmt { target, op, value, span });
        }
        Ok(stmts)
    }

    fn parse_expr(&mut self) -> Result<Expr, ParseError> {
        let cond = self.parse_or()?;
        if matches!(self.peek().kind, TokenKind::Question) {
            self.bump();
            let then_expr = self.parse_expr()?;
            self.expect(&TokenKind::Colon, "Expected `:` in ternary expression `cond ? a : b`.")?;
            let else_expr = self.parse_expr()?;
            Ok(Expr::Ternary {
                cond: Box::new(cond),
                then_expr: Box::new(then_expr),
                else_expr: Box::new(else_expr),
            })
        } else {
            Ok(cond)
        }
    }

    fn parse_or(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.parse_and()?;
        while matches!(self.peek().kind, TokenKind::OrOr) {
            self.bump();
            let right = self.parse_and()?;
            left = Expr::Binary(BinOp::Or, Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.parse_cmp()?;
        while matches!(self.peek().kind, TokenKind::AndAnd) {
            self.bump();
            let right = self.parse_cmp()?;
            left = Expr::Binary(BinOp::And, Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_cmp(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.parse_add()?;
        loop {
            let op = match self.peek().kind {
                TokenKind::EqEq => Some(BinOp::Eq),
                TokenKind::BangEq => Some(BinOp::Neq),
                TokenKind::Lt => Some(BinOp::Lt),
                TokenKind::Gt => Some(BinOp::Gt),
                TokenKind::LtEq => Some(BinOp::LtEq),
                TokenKind::GtEq => Some(BinOp::GtEq),
                _ => None,
            };
            if let Some(op) = op {
                self.bump();
                let right = self.parse_add()?;
                left = Expr::Binary(op, Box::new(left), Box::new(right));
            } else {
                break;
            }
        }
        Ok(left)
    }

    fn parse_add(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.parse_mul()?;
        loop {
            match self.peek().kind {
                TokenKind::Plus => {
                    self.bump();
                    let right = self.parse_mul()?;
                    left = Expr::Binary(BinOp::Add, Box::new(left), Box::new(right));
                }
                TokenKind::Minus => {
                    self.bump();
                    let right = self.parse_mul()?;
                    left = Expr::Binary(BinOp::Sub, Box::new(left), Box::new(right));
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn parse_mul(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.parse_unary()?;
        loop {
            match self.peek().kind {
                TokenKind::Star => {
                    self.bump();
                    let right = self.parse_unary()?;
                    left = Expr::Binary(BinOp::Mul, Box::new(left), Box::new(right));
                }
                TokenKind::Slash => {
                    self.bump();
                    let right = self.parse_unary()?;
                    left = Expr::Binary(BinOp::Div, Box::new(left), Box::new(right));
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expr, ParseError> {
        match self.peek().kind {
            TokenKind::Minus => {
                self.bump();
                Ok(Expr::UnaryNeg(Box::new(self.parse_unary()?)))
            }
            TokenKind::Bang => {
                self.bump();
                Ok(Expr::UnaryNot(Box::new(self.parse_unary()?)))
            }
            _ => self.parse_primary(),
        }
    }

    fn parse_primary(&mut self) -> Result<Expr, ParseError> {
        let tok = self.bump();
        match tok.kind {
            TokenKind::Str(s) => Ok(Expr::Str(s)),
            TokenKind::Color(c) => Ok(Expr::Color(c)),
            TokenKind::Number(n, unit) => {
                if unit == "d" && (n - 3.0).abs() < 1e-9 {
                    return Ok(Expr::Ident("3d".into()));
                }
                if unit.is_empty() && matches!(self.peek().kind, TokenKind::DotDot) {
                    self.bump();
                    let end = match self.bump().kind {
                        TokenKind::Number(m, _) => m,
                        other => {
                            return Err(ParseError {
                                message: format!("Expected number after `..`, found {:?}", other),
                                span: tok.span,
                                fix_hint: "Write fluid ranges like `36..64`.".into(),
                            });
                        }
                    };
                    Ok(Expr::Range(n, end))
                } else {
                    Ok(Expr::Number(n, unit))
                }
            }
            TokenKind::Ident(id) => {
                if id == "true" {
                    Ok(Expr::Bool(true))
                } else if id == "false" {
                    Ok(Expr::Bool(false))
                } else if matches!(self.peek().kind, TokenKind::Dot) {
                    self.bump();
                    let (field, _) = self.expect_ident("Expected field name after `.`.")?;
                    Ok(Expr::Member(id, field))
                } else if matches!(self.peek().kind, TokenKind::LParen) {
                    self.bump();
                    let args = if id == "rgba" || id == "rgb" || id == "scroll" {
                        let mut vals = Vec::new();
                        let mut idx = 0usize;
                        while !matches!(self.peek().kind, TokenKind::RParen | TokenKind::Eof) {
                            let val = self.parse_expr()?;
                            vals.push(Prop { name: idx.to_string(), value: val, span: tok.span });
                            idx += 1;
                            self.eat_comma();
                        }
                        vals
                    } else {
                        self.parse_prop_block(TokenKind::RParen)?
                    };
                    self.expect(&TokenKind::RParen, "Close call arguments with `)`.")?;
                    Ok(Expr::Call(id, args))
                } else {
                    Ok(Expr::Ident(id))
                }
            }
            TokenKind::LParen => {
                let mut items = Vec::new();
                while !matches!(self.peek().kind, TokenKind::RParen | TokenKind::Eof) {
                    items.push(self.parse_expr()?);
                    self.eat_comma();
                }
                self.expect(&TokenKind::RParen, "Close tuple or grouping with `)`.")?;
                if items.len() == 1 {
                    Ok(items.into_iter().next().unwrap())
                } else {
                    Ok(Expr::Tuple(items))
                }
            }
            TokenKind::LBrace => {
                let props = self.parse_prop_block(TokenKind::RBrace)?;
                self.expect(&TokenKind::RBrace, "Close object literal with `}`.")?;
                Ok(Expr::Object(props))
            }
            other => Err(ParseError {
                message: format!("Expected expression, found {:?}", other),
                span: tok.span,
                fix_hint: "Provide a number, string, color, state name, or call.".into(),
            }),
        }
    }
}

fn expr_to_plain_text(e: &Expr) -> Option<String> {
    match e {
        Expr::Str(s) => Some(s.clone()),
        Expr::Color(c) => Some(c.clone()),
        Expr::Number(n, u) => Some(if n.fract() == 0.0 { format!("{}{u}", *n as i64) } else { format!("{n}{u}") }),
        Expr::Bool(b) => Some(b.to_string()),
        Expr::Ident(s) => Some(s.clone()),
        _ => None,
    }
}

fn subst_label(label: &str, env: &[(String, Expr)]) -> String {
    let mut out = label.to_string();
    for (k, v) in env {
        if let Some(txt) = expr_to_plain_text(v) {
            out = out.replace(&format!("{{{k}}}"), &txt);
        }
    }
    out
}

fn subst_expr(expr: &Expr, env: &[(String, Expr)]) -> Expr {
    match expr {
        Expr::Ident(id) => env.iter().find(|(k, _)| k == id).map(|(_, v)| v.clone()).unwrap_or_else(|| expr.clone()),
        Expr::Str(s) => Expr::Str(subst_label(s, env)),
        Expr::Tuple(items) => Expr::Tuple(items.iter().map(|e| subst_expr(e, env)).collect()),
        Expr::List(items) => Expr::List(items.iter().map(|e| subst_expr(e, env)).collect()),
        Expr::Call(name, args) => Expr::Call(name.clone(), args.iter().map(|p| Prop { name: p.name.clone(), value: subst_expr(&p.value, env), span: p.span }).collect()),
        Expr::Object(props) => Expr::Object(props.iter().map(|p| Prop { name: p.name.clone(), value: subst_expr(&p.value, env), span: p.span }).collect()),
        Expr::UnaryNeg(e) => Expr::UnaryNeg(Box::new(subst_expr(e, env))),
        Expr::UnaryNot(e) => Expr::UnaryNot(Box::new(subst_expr(e, env))),
        Expr::Binary(op, a, b) => Expr::Binary(*op, Box::new(subst_expr(a, env)), Box::new(subst_expr(b, env))),
        Expr::Ternary { cond, then_expr, else_expr } => Expr::Ternary {
            cond: Box::new(subst_expr(cond, env)),
            then_expr: Box::new(subst_expr(then_expr, env)),
            else_expr: Box::new(subst_expr(else_expr, env)),
        },
        other => other.clone(),
    }
}

fn subst_node(node: &Node, env: &[(String, Expr)]) -> Node {
    Node {
        kind: node.kind.clone(),
        label: node.label.as_ref().map(|l| subst_label(l, env)),
        props: node.props.iter().map(|p| Prop { name: p.name.clone(), value: subst_expr(&p.value, env), span: p.span }).collect(),
        on_click: node.on_click.iter().map(|s| Stmt { target: s.target.clone(), op: s.op, value: subst_expr(&s.value, env), span: s.span }).collect(),
        on_submit: node.on_submit.iter().map(|s| Stmt { target: s.target.clone(), op: s.op, value: subst_expr(&s.value, env), span: s.span }).collect(),
        on_success: node.on_success.iter().map(|s| Stmt { target: s.target.clone(), op: s.op, value: subst_expr(&s.value, env), span: s.span }).collect(),
        on_error: node.on_error.iter().map(|s| Stmt { target: s.target.clone(), op: s.op, value: subst_expr(&s.value, env), span: s.span }).collect(),
        on_close: node.on_close.iter().map(|s| Stmt { target: s.target.clone(), op: s.op, value: subst_expr(&s.value, env), span: s.span }).collect(),
        children: node.children.iter().map(|c| subst_node(c, env)).collect(),
        span: node.span,
    }
}

fn expand_nodes(nodes: Vec<Node>, defs: &[ComponentDef], depth: usize) -> Vec<Node> {
    if defs.is_empty() || depth > 8 {
        return nodes;
    }
    let mut out = Vec::new();
    for mut node in nodes {
        if let Some(def) = defs.iter().find(|d| d.name == node.kind) {
            let mut env: Vec<(String, Expr)> = Vec::new();
            for p in &node.props {
                env.push((p.name.clone(), p.value.clone()));
            }
            if let Some(lbl) = &node.label
                && let Some(first_param) = def.params.first()
                    && !env.iter().any(|(k, _)| k == first_param) {
                        env.push((first_param.clone(), Expr::Str(lbl.clone())));
                    }
            let instantiated: Vec<Node> = def.body.iter().map(|n| subst_node(n, &env)).collect();
            out.extend(expand_nodes(instantiated, defs, depth + 1));
        } else {
            node.children = expand_nodes(node.children, defs, depth + 1);
            out.push(node);
        }
    }
    out
}

fn expand_components(prog: &mut Program) {
    if prog.components.is_empty() {
        return;
    }
    let defs = prog.components.clone();
    for page in &mut prog.pages {
        let old = std::mem::take(&mut page.nodes);
        page.nodes = expand_nodes(old, &defs, 0);
    }
}
