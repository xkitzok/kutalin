use crate::ast::*;
use crate::lexer::{Token, Lexer};
use miette::Diagnostic;
use std::fmt;

#[derive(Debug, Clone, Diagnostic)]
pub enum ParseError {
    #[diagnostic(code(kutalinc::parse::unexpected_token))]
    UnexpectedToken(Token, usize),
    #[diagnostic(code(kutalinc::parse::unexpected_eof))]
    UnexpectedEof,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::UnexpectedToken(tok, pos) => {
                write!(f, "Unexpected token {:?} at byte position {}", tok, pos)
            }
            ParseError::UnexpectedEof => write!(f, "Unexpected end of input"),
        }
    }
}

impl std::error::Error for ParseError {}

pub struct Parser<'a> {
    lexer: Lexer<'a>,
    current: Token,
    pos: usize,
}

impl<'a> Parser<'a> {
    pub fn new(source: &'a str) -> Self {
        let mut lexer = Lexer::new(source);
        let current = lexer.next_token();
        Parser { lexer, current, pos: 0 }
    }

    fn advance(&mut self) {
        self.current = self.lexer.next_token();
    }

    fn peek(&self) -> &Token { &self.current }

    fn expect(&mut self, expected: Token) -> Result<(), ParseError> {
        if self.current == expected {
            self.advance();
            Ok(())
        } else {
            Err(ParseError::UnexpectedToken(self.current.clone(), self.pos))
        }
    }

    fn expect_ident(&mut self) -> Result<String, ParseError> {
        match &self.current {
            Token::Ident(s) => {
                let s = s.clone();
                self.advance();
                Ok(s)
            }
            _ => Err(ParseError::UnexpectedToken(self.current.clone(), self.pos)),
        }
    }

    fn check(&self, t: Token) -> bool { self.current == t }

    fn is_eof(&self) -> bool { matches!(self.current, Token::Eof) }

    pub fn parse_module(&mut self) -> Result<Module, ParseError> {
        let mut includes = vec![];
        let mut items = vec![];
        while !self.is_eof() {
            if matches!(self.peek(), Token::IncludeDirective) {
                includes.push(self.parse_include()?);
            } else {
                items.push(self.parse_item()?);
            }
        }
        Ok(Module { includes, items })
    }

    fn parse_include(&mut self) -> Result<Include, ParseError> {
        self.expect(Token::IncludeDirective)?;
        self.expect(Token::Lt)?;
        let mut path = vec![];
        loop {
            path.push(self.expect_ident()?);
            if self.check(Token::Dot) { self.advance(); } else { break; }
        }
        self.expect(Token::Gt)?;
        self.expect(Token::Semicolon)?;
        Ok(Include { path })
    }

    fn parse_item(&mut self) -> Result<Item, ParseError> {
        match self.peek() {
            Token::Let => {
                self.advance();
                let name = self.expect_ident()?;
                self.expect(Token::Eq)?;
                let init = self.parse_expr()?;
                self.expect(Token::Semicolon)?;
                Ok(Item::Let { name, init })
            }
            Token::Fun => {
                self.advance();
                let name = self.expect_ident()?;
                self.expect(Token::LParen)?;
                let mut params = vec![];
                if !self.check(Token::RParen) {
                    loop {
                        params.push(Param { name: self.expect_ident()? });
                        if self.check(Token::Comma) { self.advance(); } else { break; }
                    }
                }
                self.expect(Token::RParen)?;
                let body = self.parse_block()?;
                Ok(Item::Fun { name, params, body })
            }
            Token::Class => {
                self.advance();
                let name = self.expect_ident()?;
                self.expect(Token::LBrace)?;
                let mut fields = vec![];
                while !self.check(Token::RBrace) {
                    self.expect(Token::Let)?;
                    let fname = self.expect_ident()?;
                    self.expect(Token::Eq)?;
                    let finit = self.parse_expr()?;
                    self.expect(Token::Semicolon)?;
                    fields.push(FieldDecl { name: fname, init: finit });
                }
                self.expect(Token::RBrace)?;
                Ok(Item::Class { name, fields })
            }
            _ => Err(ParseError::UnexpectedToken(self.current.clone(), self.pos)),
        }
    }

    fn parse_block(&mut self) -> Result<Block, ParseError> {
        self.expect(Token::LBrace)?;
        let mut stmts = vec![];
        while !self.check(Token::RBrace) {
            stmts.push(self.parse_stmt()?);
        }
        self.expect(Token::RBrace)?;
        Ok(Block { stmts })
    }

    fn parse_stmt(&mut self) -> Result<Stmt, ParseError> {
        match self.peek() {
            Token::Let => {
                self.advance();
                let name = self.expect_ident()?;
                self.expect(Token::Eq)?;
                let init = self.parse_expr()?;
                self.expect(Token::Semicolon)?;
                Ok(Stmt::Let { name, init })
            }
            Token::Return => {
                self.advance();
                if self.check(Token::Semicolon) {
                    self.advance();
                    Ok(Stmt::Return(None))
                } else {
                    let e = self.parse_expr()?;
                    self.expect(Token::Semicolon)?;
                    Ok(Stmt::Return(Some(e)))
                }
            }
            Token::If => {
                self.advance();
                self.expect(Token::LParen)?;
                let cond = self.parse_expr()?;
                self.expect(Token::RParen)?;
                let then_body = self.parse_block()?;
                let else_body = if self.check(Token::Else) {
                    self.advance();
                    Some(self.parse_block()?)
                } else { None };
                Ok(Stmt::If { cond, then_body, else_body })
            }
            Token::While => {
                self.advance();
                self.expect(Token::LParen)?;
                let cond = self.parse_expr()?;
                self.expect(Token::RParen)?;
                let body = self.parse_block()?;
                Ok(Stmt::While { cond, body })
            }
            Token::Ident(_) => {
                let id = self.expect_ident()?;
                if self.check(Token::Eq) {
                    self.advance();
                    let value = self.parse_expr()?;
                    self.expect(Token::Semicolon)?;
                    Ok(Stmt::Assign { target: AssignTarget::Var(id), value })
                } else if self.check(Token::Dot) {
                    self.advance();
                    let field = self.expect_ident()?;
                    if self.check(Token::Eq) {
                        self.advance();
                        let value = self.parse_expr()?;
                        self.expect(Token::Semicolon)?;
                        Ok(Stmt::Assign { target: AssignTarget::FieldAccess { object: id, field }, value })
                    } else {
                        let expr = Expr::FieldAccess { object: id, field };
                        self.expect(Token::Semicolon)?;
                        Ok(Stmt::Expr(expr))
                    }
                } else {
                    let expr = self.parse_postfix_ident(id)?;
                    self.expect(Token::Semicolon)?;
                    Ok(Stmt::Expr(expr))
                }
            }
            _ => {
                let expr = self.parse_expr()?;
                self.expect(Token::Semicolon)?;
                Ok(Stmt::Expr(expr))
            }
        }
    }

    fn parse_postfix_ident(&mut self, id: String) -> Result<Expr, ParseError> {
        if self.check(Token::LParen) {
            self.advance();
            let mut args = vec![];
            if !self.check(Token::RParen) {
                loop {
                    args.push(self.parse_expr()?);
                    if self.check(Token::Comma) { self.advance(); } else { break; }
                }
            }
            self.expect(Token::RParen)?;
            Ok(Expr::Call { func: id, args })
        } else if self.check(Token::Dot) {
            self.advance();
            let field = self.expect_ident()?;
            Ok(Expr::FieldAccess { object: id, field })
        } else {
            Ok(Expr::Var(id))
        }
    }

    fn parse_expr(&mut self) -> Result<Expr, ParseError> {
        self.parse_or()
    }

    fn parse_or(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.parse_and()?;
        while self.check(Token::OrOr) {
            self.advance();
            let right = self.parse_and()?;
            left = Expr::Binary { op: BinOp::Or, left: Box::new(left), right: Box::new(right) };
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.parse_equality()?;
        while self.check(Token::AndAnd) {
            self.advance();
            let right = self.parse_equality()?;
            left = Expr::Binary { op: BinOp::And, left: Box::new(left), right: Box::new(right) };
        }
        Ok(left)
    }

    fn parse_equality(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.parse_comparison()?;
        loop {
            let op = if self.check(Token::EqEq) { BinOp::Eq }
                else if self.check(Token::Neq) { BinOp::Neq }
                else { break };
            self.advance();
            let right = self.parse_comparison()?;
            left = Expr::Binary { op, left: Box::new(left), right: Box::new(right) };
        }
        Ok(left)
    }

    fn parse_comparison(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.parse_term()?;
        loop {
            let op = if self.check(Token::Lt) { BinOp::Lt }
                else if self.check(Token::Le) { BinOp::Le }
                else if self.check(Token::Gt) { BinOp::Gt }
                else if self.check(Token::Ge) { BinOp::Ge }
                else { break };
            self.advance();
            let right = self.parse_term()?;
            left = Expr::Binary { op, left: Box::new(left), right: Box::new(right) };
        }
        Ok(left)
    }

    fn parse_term(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.parse_factor()?;
        loop {
            let op = if self.check(Token::Plus) { BinOp::Add }
                else if self.check(Token::Minus) { BinOp::Sub }
                else { break };
            self.advance();
            let right = self.parse_factor()?;
            left = Expr::Binary { op, left: Box::new(left), right: Box::new(right) };
        }
        Ok(left)
    }

    fn parse_factor(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.parse_unary()?;
        loop {
            let op = if self.check(Token::Star) { BinOp::Mul }
                else if self.check(Token::Slash) { BinOp::Div }
                else if self.check(Token::Percent) { BinOp::Mod }
                else { break };
            self.advance();
            let right = self.parse_unary()?;
            left = Expr::Binary { op, left: Box::new(left), right: Box::new(right) };
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expr, ParseError> {
        if self.check(Token::Minus) {
            self.advance();
            let inner = self.parse_unary()?;
            Ok(Expr::Unary { op: UnaryOp::Neg, expr: Box::new(inner) })
        } else if self.check(Token::Bang) {
            self.advance();
            let inner = self.parse_unary()?;
            Ok(Expr::Unary { op: UnaryOp::Not, expr: Box::new(inner) })
        } else {
            self.parse_primary()
        }
    }

    fn parse_primary(&mut self) -> Result<Expr, ParseError> {
        match self.current.clone() {
            Token::Int(n) => { self.advance(); Ok(Expr::IntLiteral(n)) }
            Token::Float(f) => { self.advance(); Ok(Expr::FloatLiteral(f)) }
            Token::String(s) => { self.advance(); Ok(Expr::StringLiteral(s)) }
            Token::Char(c) => { self.advance(); Ok(Expr::CharLiteral(c)) }
            Token::True => { self.advance(); Ok(Expr::BoolLiteral(true)) }
            Token::False => { self.advance(); Ok(Expr::BoolLiteral(false)) }
            Token::Ident(name) => {
                self.advance();
                self.parse_postfix_ident(name)
            }
            Token::LParen => {
                self.advance();
                let expr = self.parse_expr()?;
                self.expect(Token::RParen)?;
                Ok(expr)
            }
            _ => Err(ParseError::UnexpectedToken(self.current.clone(), self.pos)),
        }
    }
}