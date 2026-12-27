use anyhow::{Result, bail};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TokenKind {
    Ident(String),
    Str(String),
    LBrace,
    RBrace,
    Equals,
    Plus,
    Minus,
    Star,
    Slash,
    LParen,
    RParen,
    EqEq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    LBracket,
    RBracket,
    Comma,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub line: usize,
}

#[derive(Clone, Debug)]
pub struct Cursor {
    tokens: Vec<Token>,
    pos: usize,
}

impl Cursor {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    pub fn is_eof(&self) -> bool {
        self.pos >= self.tokens.len()
    }

    pub fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    pub fn peek_kind(&self) -> Option<&TokenKind> {
        self.tokens.get(self.pos).map(|token| &token.kind)
    }

    pub fn bump(&mut self) -> Option<Token> {
        let token = self.tokens.get(self.pos).cloned();
        if token.is_some() {
            self.pos += 1;
        }
        token
    }

    pub fn eat_lbrace(&mut self) -> bool {
        if matches!(self.peek_kind(), Some(TokenKind::LBrace)) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    pub fn eat_rbrace(&mut self) -> bool {
        if matches!(self.peek_kind(), Some(TokenKind::RBrace)) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    pub fn expect_ident(&mut self, what: &str) -> Result<(String, usize)> {
        match self.bump() {
            Some(Token {
                kind: TokenKind::Ident(value),
                line,
            }) => Ok((value, line)),
            Some(Token { kind, line }) => {
                bail!("line {line}: expected {what}, found {}", describe(&kind))
            }
            None => bail!("unexpected end of file; expected {what}"),
        }
    }

    pub fn expect_string(&mut self, what: &str) -> Result<(String, usize)> {
        match self.bump() {
            Some(Token {
                kind: TokenKind::Str(value),
                line,
            }) => Ok((value, line)),
            Some(Token { kind, line }) => {
                bail!("line {line}: expected {what}, found {}", describe(&kind))
            }
            None => bail!("unexpected end of file; expected {what}"),
        }
    }

    pub fn expect_lbrace(&mut self, what: &str) -> Result<usize> {
        match self.bump() {
            Some(Token {
                kind: TokenKind::LBrace,
                line,
            }) => Ok(line),
            Some(Token { kind, line }) => {
                bail!(
                    "line {line}: expected `{{` {what}, found {}",
                    describe(&kind)
                )
            }
            None => bail!("unexpected end of file; expected `{{` {what}"),
        }
    }
}

fn describe(kind: &TokenKind) -> &'static str {
    match kind {
        TokenKind::Ident(_) => "an identifier",
        TokenKind::Str(_) => "a string",
        TokenKind::LBrace => "`{`",
        TokenKind::RBrace => "`}`",
        TokenKind::Equals => "`=`",
        TokenKind::Plus => "`+`",
        TokenKind::Minus => "`-`",
        TokenKind::Star => "`*`",
        TokenKind::Slash => "`/`",
        TokenKind::LParen => "`(`",
        TokenKind::RParen => "`)`",
        TokenKind::EqEq => "`==`",
        TokenKind::Ne => "`!=`",
        TokenKind::Lt => "`<`",
        TokenKind::Le => "`<=`",
        TokenKind::Gt => "`>`",
        TokenKind::Ge => "`>=`",
        TokenKind::LBracket => "`[`",
        TokenKind::RBracket => "`]`",
        TokenKind::Comma => "`,`",
    }
}

/// Lex the tiny line-oriented syntax shared by prototype APL and APF.
///
/// - a line whose first non-whitespace character is `#` is a comment;
/// - tokens are identifiers, double-quoted strings, `{`, and `}`;
/// - newlines are whitespace. Block boundaries and node arity carry the structure.
pub fn lex(source: &str) -> Result<Vec<Token>> {
    let mut tokens = Vec::new();

    for (index, line) in source.lines().enumerate() {
        let line_no = index + 1;
        let trimmed = line.trim_start();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }

        let chars: Vec<char> = line.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            match chars[i] {
                ' ' | '\t' | '\r' => i += 1,
                '{' => {
                    tokens.push(Token {
                        kind: TokenKind::LBrace,
                        line: line_no,
                    });
                    i += 1;
                }
                '}' => {
                    tokens.push(Token {
                        kind: TokenKind::RBrace,
                        line: line_no,
                    });
                    i += 1;
                }
                '=' => {
                    if chars.get(i + 1) == Some(&'=') {
                        tokens.push(Token {
                            kind: TokenKind::EqEq,
                            line: line_no,
                        });
                        i += 2;
                    } else {
                        tokens.push(Token {
                            kind: TokenKind::Equals,
                            line: line_no,
                        });
                        i += 1;
                    }
                }
                '!' => {
                    if chars.get(i + 1) == Some(&'=') {
                        tokens.push(Token {
                            kind: TokenKind::Ne,
                            line: line_no,
                        });
                        i += 2;
                    } else {
                        bail!("line {line_no}: unexpected `!`; only `!=` is supported");
                    }
                }
                '<' => {
                    if chars.get(i + 1) == Some(&'=') {
                        tokens.push(Token {
                            kind: TokenKind::Le,
                            line: line_no,
                        });
                        i += 2;
                    } else {
                        tokens.push(Token {
                            kind: TokenKind::Lt,
                            line: line_no,
                        });
                        i += 1;
                    }
                }
                '>' => {
                    if chars.get(i + 1) == Some(&'=') {
                        tokens.push(Token {
                            kind: TokenKind::Ge,
                            line: line_no,
                        });
                        i += 2;
                    } else {
                        tokens.push(Token {
                            kind: TokenKind::Gt,
                            line: line_no,
                        });
                        i += 1;
                    }
                }
                '[' => {
                    tokens.push(Token {
                        kind: TokenKind::LBracket,
                        line: line_no,
                    });
                    i += 1;
                }
                ']' => {
                    tokens.push(Token {
                        kind: TokenKind::RBracket,
                        line: line_no,
                    });
                    i += 1;
                }
                ',' => {
                    tokens.push(Token {
                        kind: TokenKind::Comma,
                        line: line_no,
                    });
                    i += 1;
                }
                '+' => {
                    tokens.push(Token {
                        kind: TokenKind::Plus,
                        line: line_no,
                    });
                    i += 1;
                }
                '-' => {
                    tokens.push(Token {
                        kind: TokenKind::Minus,
                        line: line_no,
                    });
                    i += 1;
                }
                '*' => {
                    tokens.push(Token {
                        kind: TokenKind::Star,
                        line: line_no,
                    });
                    i += 1;
                }
                '/' => {
                    tokens.push(Token {
                        kind: TokenKind::Slash,
                        line: line_no,
                    });
                    i += 1;
                }
                '(' => {
                    tokens.push(Token {
                        kind: TokenKind::LParen,
                        line: line_no,
                    });
                    i += 1;
                }
                ')' => {
                    tokens.push(Token {
                        kind: TokenKind::RParen,
                        line: line_no,
                    });
                    i += 1;
                }
                '"' => {
                    i += 1;
                    let mut value = String::new();
                    let mut closed = false;
                    while i < chars.len() {
                        let ch = chars[i];
                        i += 1;
                        if ch == '"' {
                            closed = true;
                            break;
                        }
                        if ch == '\\' {
                            if i >= chars.len() {
                                bail!("line {line_no}: unterminated escape in string");
                            }
                            let escaped = chars[i];
                            i += 1;
                            match escaped {
                                'n' => value.push('\n'),
                                'r' => value.push('\r'),
                                't' => value.push('\t'),
                                '"' => value.push('"'),
                                '\\' => value.push('\\'),
                                other => {
                                    bail!("line {line_no}: unsupported string escape `\\{other}`")
                                }
                            }
                        } else {
                            value.push(ch);
                        }
                    }
                    if !closed {
                        bail!("line {line_no}: unterminated string literal");
                    }
                    tokens.push(Token {
                        kind: TokenKind::Str(value),
                        line: line_no,
                    });
                }
                _ => {
                    let start = i;
                    while i < chars.len()
                        && !chars[i].is_whitespace()
                        && !matches!(
                            chars[i],
                            '{' | '}'
                                | '"'
                                | '='
                                | '!'
                                | '<'
                                | '>'
                                | '+'
                                | '-'
                                | '*'
                                | '/'
                                | '('
                                | ')'
                                | '['
                                | ']'
                                | ','
                        )
                    {
                        i += 1;
                    }
                    let ident: String = chars[start..i].iter().collect();
                    tokens.push(Token {
                        kind: TokenKind::Ident(ident),
                        line: line_no,
                    });
                }
            }
        }
    }

    Ok(tokens)
}
