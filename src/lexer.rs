#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    Program,
    Var,
    Const,
    Integer,
    Function,
    Begin,
    End,
    If,
    Then,
    Else,
    While,
    Do,
    Read,
    Write,

    Ident(String),
    Number(i64),

    Plus,
    Minus,
    Star,
    Slash,
    Assign,
    Equal,
    Less,
    Greater,
    LessEq,
    GreaterEq,
    NotEq,
    Comma,
    Semi,
    Dot,
    Colon,
    LParen,
    RParen,

    Eof,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub kind: TokenKind,
    pub line: usize,
    pub col: usize,
}

pub struct Lexer {
    chars: Vec<char>,
    pos: usize,
    line: usize,
    col: usize,
}

impl Lexer {
    pub fn new(input: &str) -> Self {
        Self {
            chars: input.chars().collect(),
            pos: 0,
            line: 1,
            col: 1,
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn bump(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.pos += 1;
        if ch == '\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Some(ch)
    }

    fn match_next(&mut self, expected: char) -> bool {
        if self.peek() == Some(expected) {
            // 修正：= 改为 ==
            self.bump();
            true
        } else {
            false
        }
    }

    fn skip_ws_and_comments(&mut self) {
        loop {
            while matches!(self.peek(), Some(c) if c.is_whitespace()) {
                self.bump();
            }
            if self.peek() == Some('{') {
                self.bump();
                while let Some(ch) = self.bump() {
                    // 修正：dump 改为 bump
                    if ch == '}' {
                        break;
                    }
                }
                continue;
            }
            break;
        }
    }

    fn lex_ident_or_keyword(&mut self) -> TokenKind {
        let mut s = String::new();
        while let Some(c) = self.peek() {
            if c.is_alphabetic() || c == '_' {
                s.push(c);
                self.bump();
            } else {
                break;
            }
        }
        match s.as_str() {
            "program" => TokenKind::Program,
            "var" => TokenKind::Var,
            "const" => TokenKind::Const,
            "integer" => TokenKind::Integer,
            "function" => TokenKind::Function,
            "begin" => TokenKind::Begin,
            "end" => TokenKind::End,
            "if" => TokenKind::If,
            "then" => TokenKind::Then,
            "else" => TokenKind::Else,
            "while" => TokenKind::While,
            "do" => TokenKind::Do,
            "read" => TokenKind::Read,
            "write" => TokenKind::Write,
            _ => TokenKind::Ident(s),
        }
    }

    fn lex_number(&mut self) -> TokenKind {
        let mut s = String::new();
        while let Some(c) = self.peek() {
            if c.is_ascii_digit() {
                s.push(c);
                self.bump();
            } else {
                break;
            }
        }
        let n = s.parse::<i64>().unwrap();
        TokenKind::Number(n)
    }

    pub fn next_token(&mut self) -> Token {
        self.skip_ws_and_comments();
        let line = self.line;
        let col = self.col;

        let kind = match self.peek() {
            None => TokenKind::Eof,
            Some(c) if c.is_ascii_alphabetic() => self.lex_ident_or_keyword(),
            Some(c) if c.is_ascii_digit() => self.lex_number(),
            Some(':') => {
                self.bump();
                if self.match_next('=') {
                    TokenKind::Assign
                } else {
                    TokenKind::Colon
                }
            }
            Some('+') => {
                self.bump();
                TokenKind::Plus
            }
            Some('-') => {
                self.bump();
                TokenKind::Minus
            }
            Some('*') => {
                self.bump();
                TokenKind::Star
            }
            Some('/') => {
                self.bump();
                TokenKind::Slash
            }
            Some('(') => {
                self.bump();
                TokenKind::LParen
            }
            Some(')') => {
                self.bump();
                TokenKind::RParen
            }
            Some(',') => {
                self.bump();
                TokenKind::Comma
            }
            Some(';') => {
                self.bump();
                TokenKind::Semi
            }
            Some('.') => {
                self.bump();
                TokenKind::Dot
            }
            Some('<') => {
                self.bump();
                if self.match_next('=') {
                    TokenKind::LessEq
                } else if self.match_next('>') {
                    TokenKind::NotEq
                } else {
                    TokenKind::Less
                }
            }
            Some('>') => {
                self.bump();
                if self.match_next('=') {
                    TokenKind::GreaterEq
                } else {
                    TokenKind::Greater
                }
            }
            Some('=') => {
                self.bump();
                TokenKind::Equal
            }
            Some(other) => {
                panic!("Unknown character '{}' at {}:{}", other, line, col);
            }
        };
        Token { kind, line, col }
    }

    pub fn tokenize(mut self) -> Vec<Token> {
        let mut tokens = Vec::new();
        loop {
            let tok = self.next_token();
            let eof = tok.kind == TokenKind::Eof;
            tokens.push(tok);
            if eof {
                break;
            }
        }
        tokens
    }
}

// 将TokenKind映射到类别号（参考教材附表）
pub fn token_kind_to_class(kind: &TokenKind) -> u16 {
    match kind {
        TokenKind::Program => 13,
        TokenKind::Var => 14,
        TokenKind::Const => 15,
        TokenKind::Integer => 21,
        TokenKind::Function => 16,
        TokenKind::Begin => 17,
        TokenKind::End => 18,
        TokenKind::If => 19,
        TokenKind::Then => 20,
        TokenKind::Else => 22,
        TokenKind::While => 23,
        TokenKind::Do => 24,
        TokenKind::Read => 25,
        TokenKind::Write => 26,
        TokenKind::Ident(_) => 27,
        TokenKind::Number(_) => 28,
        TokenKind::Plus => 1,
        TokenKind::Minus => 2,
        TokenKind::Star => 3,
        TokenKind::Slash => 4,
        TokenKind::Assign => 5,
        TokenKind::Equal => 6,
        TokenKind::Less => 7,
        TokenKind::Greater => 8,
        TokenKind::LessEq => 9,
        TokenKind::GreaterEq => 10,
        TokenKind::NotEq => 11,
        TokenKind::Comma => 29,
        TokenKind::Semi => 30,
        TokenKind::Dot => 31,
        TokenKind::Colon => 34,
        TokenKind::LParen => 32,
        TokenKind::RParen => 33,
        TokenKind::Eof => 0,
    }
}

// 获取Token的文本表示
pub fn token_text(kind: &TokenKind) -> String {
    match kind {
        TokenKind::Program => "program".to_string(),
        TokenKind::Var => "var".to_string(),
        TokenKind::Const => "const".to_string(),
        TokenKind::Integer => "integer".to_string(),
        TokenKind::Function => "function".to_string(),
        TokenKind::Begin => "begin".to_string(),
        TokenKind::End => "end".to_string(),
        TokenKind::If => "if".to_string(),
        TokenKind::Then => "then".to_string(),
        TokenKind::Else => "else".to_string(),
        TokenKind::While => "while".to_string(),
        TokenKind::Do => "do".to_string(),
        TokenKind::Read => "read".to_string(),
        TokenKind::Write => "write".to_string(),
        TokenKind::Ident(s) => s.clone(),
        TokenKind::Number(n) => n.to_string(),
        TokenKind::Plus => "+".to_string(),
        TokenKind::Minus => "-".to_string(),
        TokenKind::Star => "*".to_string(),
        TokenKind::Slash => "/".to_string(),
        TokenKind::Assign => ":=".to_string(),
        TokenKind::Equal => "=".to_string(),
        TokenKind::Less => "<".to_string(),
        TokenKind::Greater => ">".to_string(),
        TokenKind::LessEq => "<=".to_string(),
        TokenKind::GreaterEq => ">=".to_string(),
        TokenKind::NotEq => "<>".to_string(),
        TokenKind::Comma => ",".to_string(),
        TokenKind::Semi => ";".to_string(),
        TokenKind::Dot => ".".to_string(),
        TokenKind::Colon => ":".to_string(),
        TokenKind::LParen => "(".to_string(),
        TokenKind::RParen => ")".to_string(),
        TokenKind::Eof => "EOF".to_string(),
    }
}
