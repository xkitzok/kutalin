use serde::{Serialize, Deserialize};

/// Fully typed intermediate representation.
/// This is what gets serialized to .kvm (JSON) and read by the codegen.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IRModule {
    pub includes: Vec<String>,          // e.g. ["std::io"]
    pub globals: Vec<IRGlobal>,
    pub functions: Vec<IRFunction>,
    pub classes: Vec<IRClass>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IRGlobal {
    pub name: String,
    pub ty: String,          // Rust type string e.g. "i32", "String"
    pub init: IRExpr,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IRFunction {
    pub name: String,
    pub params: Vec<(String, String)>,   // (name, type)
    pub ret_ty: String,                  // return type
    pub body: Vec<IRStmt>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IRClass {
    pub name: String,
    pub fields: Vec<(String, String)>,   // (name, type)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum IRStmt {
    Let { name: String, ty: String, init: IRExpr },
    Expr(IRExpr),
    Return(Option<IRExpr>),
    If { cond: IRExpr, then_body: Vec<IRStmt>, else_body: Option<Vec<IRStmt>> },
    While { cond: IRExpr, body: Vec<IRStmt> },
    Assign { target: IRAssignTarget, value: IRExpr },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum IRAssignTarget {
    Var(String),
    FieldAccess { object: String, field: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum IRExpr {
    IntLiteral(i64),
    FloatLiteral(f64),
    StringLiteral(String),
    CharLiteral(char),
    BoolLiteral(bool),
    Var(String),
    Binary { op: String, left: Box<IRExpr>, right: Box<IRExpr> }, // op as string for simplicity
    Unary { op: String, expr: Box<IRExpr> },
    Call { func: String, args: Vec<IRExpr> },
    FieldAccess { object: String, field: String },
    Struct { name: String, fields: Vec<(String, IRExpr)> },
    // Explicit type annotation could be omitted because IR is typed by construction,
    // but we may store result type if needed. For codegen we rely on known variable types.
}
