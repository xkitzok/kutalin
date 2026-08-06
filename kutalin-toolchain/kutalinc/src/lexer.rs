/// A minimal hand-rolled lexer – no external dependencies.
#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Let, Fun, Class, If, Else, While, Return, True, False,
    IncludeDirective,
    Semicolon, Comma, Colon, Dot,
    LBrace, RBrace, LParen, RParen,
    Eq, EqEq, Neq, Lt, Le, Gt, Ge,
    Plus, Minus, Star, Slash, Percent,
    AndAnd, OrOr, Bang,
    Int(i64), Float(f64), String(String), Char(char),
    Ident(String),
    Eof,
}

pub struct Lexer<'a> {
    chars: std::iter::Peekable<std::str::Chars<'a>>,
    source: &'a str,
    pos: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(source: &'a str) -> Self {
        Lexer { chars: source.chars().peekable(), source, pos: 0 }
    }

    fn peek_char(&mut self) -> Option<char> {
        self.chars.peek().copied()
    }

    fn advance_char(&mut self) -> Option<char> {
        let ch = self.chars.next();
        if ch.is_some() { self.pos += 1; }
        ch
    }

    fn skip_whitespace_and_comments(&mut self) {
        loop {
            match self.peek_char() {
                Some(' ' | '\t' | '\n' | '\r') => { self.advance_char(); }
                Some('/') => {
                    self.advance_char();
                    if self.peek_char() == Some('/') {
                        self.advance_char();
                        while let Some(c) = self.peek_char() {
                            if c == '\n' { break; }
                            self.advance_char();
                        }
                    } else {
                        // division operator – put back the '/'
                        // We can't un-read a character easily, so we store a flag.
                        // For simplicity, treat single '/' as division token.
                        // Return from this call and let the main lexer handle '/'.
                        break;
                    }
                }
                _ => break,
            }
        }
    }

    pub fn next_token(&mut self) -> Token {
        self.skip_whitespace_and_comments();
        let ch = match self.peek_char() {
            Some(c) => c,
            None => return Token::Eof,
        };

        match ch {
            ';' => { self.advance_char(); Token::Semicolon }
            ',' => { self.advance_char(); Token::Comma }
            ':' => { self.advance_char(); Token::Colon }
            '.' => { self.advance_char(); Token::Dot }
            '{' => { self.advance_char(); Token::LBrace }
            '}' => { self.advance_char(); Token::RBrace }
            '(' => { self.advance_char(); Token::LParen }
            ')' => { self.advance_char(); Token::RParen }
            '=' => {
                self.advance_char();
                if self.peek_char() == Some('=') { self.advance_char(); Token::EqEq }
                else { Token::Eq }
            }
            '!' => {
                self.advance_char();
                if self.peek_char() == Some('=') { self.advance_char(); Token::Neq }
                else { Token::Bang }
            }
            '<' => {
                self.advance_char();
                if self.peek_char() == Some('=') { self.advance_char(); Token::Le }
                else { Token::Lt }
            }
            '>' => {
                self.advance_char();
                if self.peek_char() == Some('=') { self.advance_char(); Token::Ge }
                else { Token::Gt }
            }
            '+' => { self.advance_char(); Token::Plus }
            '-' => { self.advance_char(); Token::Minus }
            '*' => { self.advance_char(); Token::Star }
            '/' => { self.advance_char(); Token::Slash }
            '%' => { self.advance_char(); Token::Percent }
            '&' => {
                self.advance_char();
                if self.peek_char() == Some('&') { self.advance_char(); Token::AndAnd }
                else { self.advance_char(); Token::Ident("&".into()) } // fallback
            }
            '|' => {
                self.advance_char();
                if self.peek_char() == Some('|') { self.advance_char(); Token::OrOr }
                else { self.advance_char(); Token::Ident("|".into()) }
            }
            '"' => {
                self.advance_char(); // skip opening quote
                let mut s = String::new();
                loop {
                    match self.peek_char() {
                        Some('"') => { self.advance_char(); break; }
                        Some('\\') => {
                            self.advance_char();
                            match self.peek_char() {
                                Some('n') => { s.push('\n'); self.advance_char(); }
                                Some('t') => { s.push('\t'); self.advance_char(); }
                                Some('\\') => { s.push('\\'); self.advance_char(); }
                                Some('"') => { s.push('"'); self.advance_char(); }
                                _ => { s.push('\\'); }
                            }
                        }
                        Some(c) => { s.push(c); self.advance_char(); }
                        None => break,
                    }
                }
                Token::String(s)
            }
            '\'' => {
                self.advance_char();
                let ch = if self.peek_char() == Some('\\') {
                    self.advance_char();
                    match self.peek_char() {
                        Some('n') => { self.advance_char(); '\n' }
                        Some('t') => { self.advance_char(); '\t' }
                        Some('\\') => { self.advance_char(); '\\' }
                        Some('\'') => { self.advance_char(); '\'' }
                        _ => { self.advance_char(); '?' }
                    }
                } else {
                    let c = self.peek_char().unwrap_or('?');
                    self.advance_char();
                    c
                };
                self.advance_char(); // closing '
                Token::Char(ch)
            }
            '0'..='9' => {
                let mut num_str = String::new();
                while let Some(c) = self.peek_char() {
                    if c.is_digit(10) || c == '.' {
                        num_str.push(c);
                        self.advance_char();
                    } else { break; }
                }
                if num_str.contains('.') {
                    num_str.parse::<f64>().map(Token::Float).unwrap_or(Token::Float(0.0))
                } else {
                    num_str.parse::<i64>().map(Token::Int).unwrap_or(Token::Int(0))
                }
            }
            '#' => {
                self.advance_char();
                if self.peek_char() == Some('!') {
                    self.advance_char();
                    // collect "include"
                    let mut keyword = String::new();
                    while let Some(c) = self.peek_char() {
                        if c.is_alphabetic() { keyword.push(c); self.advance_char(); }
                        else { break; }
                    }
                    if keyword == "include" { return Token::IncludeDirective; }
                    // else fallback
                }
                Token::Ident("#".into())
            }
            _ if ch.is_alphabetic() || ch == '_' => {
                let mut ident = String::new();
                while let Some(c) = self.peek_char() {
                    if c.is_alphanumeric() || c == '_' {
                        ident.push(c);
                        self.advance_char();
                    } else { break; }
                }
                match ident.as_str() {
                    "let" => Token::Let,
                    "fun" => Token::Fun,
                    "class" => Token::Class,
                    "if" => Token::If,
                    "else" => Token::Else,
                    "while" => Token::While,
                    "return" => Token::Return,
                    "true" => Token::True,
                    "false" => Token::False,
                    _ => Token::Ident(ident),
                }
            }
            _ => {
                // skip unknown characters
                self.advance_char();
                self.next_token()
            }
        }
    }
}
