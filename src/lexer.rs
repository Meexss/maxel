#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub line: usize,
    pub col: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    Ident(String),
    Str(String),
    Color(String),
    Number(f64, String), // value, optional unit suffix ("px", "vh", "deg", "ch", "rem", "%")
    LBrace,
    RBrace,
    LParen,
    RParen,
    Comma,
    Colon,
    Dot,
    DotDot,
    Eq,
    EqEq,
    BangEq,
    Lt,
    Gt,
    LtEq,
    GtEq,
    AndAnd,
    OrOr,
    PlusEq,
    MinusEq,
    Plus,
    Minus,
    Star,
    Slash,
    Bang,
    Question,
    Eof,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct LexError {
    pub message: String,
    pub span: Span,
    pub fix_hint: String,
}

pub fn tokenize(src: &str) -> Result<Vec<Token>, LexError> {
    let src = src.strip_prefix('\u{feff}').unwrap_or(src);
    let chars: Vec<char> = src.chars().collect();
    let mut i = 0;
    let mut line = 1;
    let mut col = 1;
    let mut tokens = Vec::new();

    let advance = |i: &mut usize, line: &mut usize, col: &mut usize| -> char {
        let ch = chars[*i];
        *i += 1;
        if ch == '\n' {
            *line += 1;
            *col = 1;
        } else {
            *col += 1;
        }
        ch
    };

    while i < chars.len() {
        let ch = chars[i];
        if ch.is_whitespace() {
            advance(&mut i, &mut line, &mut col);
            continue;
        }
        // Line comment: // ...
        if ch == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            while i < chars.len() && chars[i] != '\n' {
                advance(&mut i, &mut line, &mut col);
            }
            continue;
        }
        let span = Span { line, col };
        match ch {
            '{' => { advance(&mut i, &mut line, &mut col); tokens.push(Token { kind: TokenKind::LBrace, span }); }
            '}' => { advance(&mut i, &mut line, &mut col); tokens.push(Token { kind: TokenKind::RBrace, span }); }
            '(' => { advance(&mut i, &mut line, &mut col); tokens.push(Token { kind: TokenKind::LParen, span }); }
            ')' => { advance(&mut i, &mut line, &mut col); tokens.push(Token { kind: TokenKind::RParen, span }); }
            ',' => { advance(&mut i, &mut line, &mut col); tokens.push(Token { kind: TokenKind::Comma, span }); }
            ':' => { advance(&mut i, &mut line, &mut col); tokens.push(Token { kind: TokenKind::Colon, span }); }
            '=' => {
                advance(&mut i, &mut line, &mut col);
                if i < chars.len() && chars[i] == '=' {
                    advance(&mut i, &mut line, &mut col);
                    tokens.push(Token { kind: TokenKind::EqEq, span });
                } else {
                    tokens.push(Token { kind: TokenKind::Eq, span });
                }
            }
            '!' => {
                advance(&mut i, &mut line, &mut col);
                if i < chars.len() && chars[i] == '=' {
                    advance(&mut i, &mut line, &mut col);
                    tokens.push(Token { kind: TokenKind::BangEq, span });
                } else {
                    tokens.push(Token { kind: TokenKind::Bang, span });
                }
            }
            '<' => {
                advance(&mut i, &mut line, &mut col);
                if i < chars.len() && chars[i] == '=' {
                    advance(&mut i, &mut line, &mut col);
                    tokens.push(Token { kind: TokenKind::LtEq, span });
                } else {
                    tokens.push(Token { kind: TokenKind::Lt, span });
                }
            }
            '>' => {
                advance(&mut i, &mut line, &mut col);
                if i < chars.len() && chars[i] == '=' {
                    advance(&mut i, &mut line, &mut col);
                    tokens.push(Token { kind: TokenKind::GtEq, span });
                } else {
                    tokens.push(Token { kind: TokenKind::Gt, span });
                }
            }
            '&' => {
                advance(&mut i, &mut line, &mut col);
                if i < chars.len() && chars[i] == '&' {
                    advance(&mut i, &mut line, &mut col);
                    tokens.push(Token { kind: TokenKind::AndAnd, span });
                } else {
                    return Err(LexError { message: "Unexpected `&`".into(), span, fix_hint: "Use `&&` for logical AND.".into() });
                }
            }
            '|' => {
                advance(&mut i, &mut line, &mut col);
                if i < chars.len() && chars[i] == '|' {
                    advance(&mut i, &mut line, &mut col);
                    tokens.push(Token { kind: TokenKind::OrOr, span });
                } else {
                    return Err(LexError { message: "Unexpected `|`".into(), span, fix_hint: "Use `||` for logical OR.".into() });
                }
            }
            '?' => { advance(&mut i, &mut line, &mut col); tokens.push(Token { kind: TokenKind::Question, span }); }
            '*' => { advance(&mut i, &mut line, &mut col); tokens.push(Token { kind: TokenKind::Star, span }); }
            '/' => { advance(&mut i, &mut line, &mut col); tokens.push(Token { kind: TokenKind::Slash, span }); }
            '+' => {
                advance(&mut i, &mut line, &mut col);
                if i < chars.len() && chars[i] == '=' {
                    advance(&mut i, &mut line, &mut col);
                    tokens.push(Token { kind: TokenKind::PlusEq, span });
                } else {
                    tokens.push(Token { kind: TokenKind::Plus, span });
                }
            }
            '-' => {
                advance(&mut i, &mut line, &mut col);
                if i < chars.len() && chars[i] == '=' {
                    advance(&mut i, &mut line, &mut col);
                    tokens.push(Token { kind: TokenKind::MinusEq, span });
                } else {
                    tokens.push(Token { kind: TokenKind::Minus, span });
                }
            }
            '.' => {
                advance(&mut i, &mut line, &mut col);
                if i < chars.len() && chars[i] == '.' {
                    advance(&mut i, &mut line, &mut col);
                    tokens.push(Token { kind: TokenKind::DotDot, span });
                } else {
                    tokens.push(Token { kind: TokenKind::Dot, span });
                }
            }
            '"' => {
                // Support triple-quoted raw multiline strings `"""..."""` (great for `prose` Markdown blocks!)
                if i + 2 < chars.len() && chars[i + 1] == '"' && chars[i + 2] == '"' {
                    advance(&mut i, &mut line, &mut col);
                    advance(&mut i, &mut line, &mut col);
                    advance(&mut i, &mut line, &mut col);
                    let mut s = String::new();
                    let mut closed = false;
                    while i < chars.len() {
                        if i + 2 < chars.len() && chars[i] == '"' && chars[i + 1] == '"' && chars[i + 2] == '"' {
                            advance(&mut i, &mut line, &mut col);
                            advance(&mut i, &mut line, &mut col);
                            advance(&mut i, &mut line, &mut col);
                            closed = true;
                            break;
                        }
                        s.push(advance(&mut i, &mut line, &mut col));
                    }
                    if !closed {
                        return Err(LexError {
                            message: "Unterminated triple-quoted string literal".into(),
                            span,
                            fix_hint: "Close the block with `\"\"\"`.".into(),
                        });
                    }
                    tokens.push(Token { kind: TokenKind::Str(s), span });
                } else {
                    advance(&mut i, &mut line, &mut col);
                    let mut s = String::new();
                    let mut closed = false;
                    while i < chars.len() {
                        let c = advance(&mut i, &mut line, &mut col);
                        if c == '\\' && i < chars.len() {
                            let esc = advance(&mut i, &mut line, &mut col);
                            match esc {
                                'n' => s.push('\n'),
                                't' => s.push('\t'),
                                '"' => s.push('"'),
                                '\\' => s.push('\\'),
                                other => s.push(other),
                            }
                        } else if c == '"' {
                            closed = true;
                            break;
                        } else {
                            s.push(c);
                        }
                    }
                    if !closed {
                        return Err(LexError {
                            message: "Unterminated string literal".into(),
                            span,
                            fix_hint: "Add a closing `\"` quote.".into(),
                        });
                    }
                    tokens.push(Token { kind: TokenKind::Str(s), span });
                }
            }
            '#' => {
                let mut hex = String::from("#");
                advance(&mut i, &mut line, &mut col);
                while i < chars.len() && chars[i].is_ascii_hexdigit() {
                    hex.push(advance(&mut i, &mut line, &mut col));
                }
                let len = hex.len() - 1;
                if !matches!(len, 3 | 4 | 6 | 8) {
                    return Err(LexError {
                        message: format!("Invalid hex color `{hex}`"),
                        span,
                        fix_hint: "Use #RGB, #RRGGBB, or #RRGGBBAA format.".into(),
                    });
                }
                tokens.push(Token { kind: TokenKind::Color(hex), span });
            }
            c if c.is_ascii_digit() => {
                let mut num = String::new();
                while i < chars.len() && chars[i].is_ascii_digit() {
                    num.push(advance(&mut i, &mut line, &mut col));
                }
                // Check for decimal point, making sure it's not a `..` range operator
                if i < chars.len() && chars[i] == '.' && !(i + 1 < chars.len() && chars[i + 1] == '.') {
                    num.push(advance(&mut i, &mut line, &mut col));
                    while i < chars.len() && chars[i].is_ascii_digit() {
                        num.push(advance(&mut i, &mut line, &mut col));
                    }
                }
                let mut unit = String::new();
                if i < chars.len() && chars[i] == '%' {
                    unit.push(advance(&mut i, &mut line, &mut col));
                } else {
                    while i < chars.len() && chars[i].is_ascii_alphabetic() {
                        unit.push(advance(&mut i, &mut line, &mut col));
                    }
                }
                let value = num.parse::<f64>().map_err(|_| LexError {
                    message: format!("Invalid number `{num}`"),
                    span,
                    fix_hint: "Write a valid numeric literal such as 16 or 1.25.".into(),
                })?;
                tokens.push(Token { kind: TokenKind::Number(value, unit), span });
            }
            c if c.is_alphabetic() || c == '_' => {
                let mut id = String::new();
                while i < chars.len() {
                    let ch = chars[i];
                    if ch.is_alphanumeric() || ch == '_' {
                        id.push(advance(&mut i, &mut line, &mut col));
                    } else if ch == '-' && i + 1 < chars.len() && (chars[i + 1].is_alphabetic() || chars[i + 1] == '_') {
                        // Allow kebab-case identifiers like `slide-up` while keeping `count-1` as subtraction!
                        id.push(advance(&mut i, &mut line, &mut col));
                    } else {
                        break;
                    }
                }
                tokens.push(Token { kind: TokenKind::Ident(id), span });
            }
            other => {
                return Err(LexError {
                    message: format!("Unexpected character `{other}`"),
                    span,
                    fix_hint: "Remove this character or wrap text inside double quotes.".into(),
                });
            }
        }
    }

    tokens.push(Token { kind: TokenKind::Eof, span: Span { line, col } });
    Ok(tokens)
}
