use serde::{Serialize, Deserialize};

/// Top-level module (one file)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Module {
    pub includes: Vec<Include>,
    pub items: Vec<Item>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Include {
    pub path: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Item {
    Let { name: String, init: Expr },
    Fun { name: String, params: Vec<Param>, body: Block },
    Class { name: String, fields: Vec<FieldDecl> },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Param { pub name: String }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FieldDecl { pub name: String, pub init: Expr }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Block { pub stmts: Vec<Stmt> }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Stmt {
    Let { name: String, init: Expr },
    Expr(Expr),
    Return(Option<Expr>),
    If { cond: Expr, then_body: Block, else_body: Option<Block> },
    While { cond: Expr, body: Block },
    Assign { target: AssignTarget, value: Expr },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum AssignTarget {
    Var(String),
    FieldAccess { object: String, field: String },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Expr {
    IntLiteral(i64),
    FloatLiteral(f64),
    StringLiteral(String),
    CharLiteral(char),
    BoolLiteral(bool),
    Var(String),
    Binary { op: BinOp, left: Box<Expr>, right: Box<Expr> },
    Unary { op: UnaryOp, expr: Box<Expr> },
    Call { func: String, args: Vec<Expr> },
    FieldAccess { object: String, field: String },
    Struct { name: String, fields: Vec<(String, Expr)> },
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum BinOp {
    Add, Sub, Mul, Div, Mod,
    Eq, Neq, Lt, Le, Gt, Ge,
    And, Or,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum UnaryOp { Neg, Not }
