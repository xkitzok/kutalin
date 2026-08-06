use crate::ast::*;
use std::collections::HashMap;

/// Very simple type inference: just determines the Rust type of an expression
/// for code generation (no unification needed for Hello World).
pub fn infer_type(expr: &Expr, env: &HashMap<String, String>) -> String {
    match expr {
        Expr::IntLiteral(_) => "i32".into(),
        Expr::FloatLiteral(_) => "f64".into(),
        Expr::StringLiteral(_) => "String".into(),
        Expr::CharLiteral(_) => "char".into(),
        Expr::BoolLiteral(_) => "bool".into(),
        Expr::Var(name) => env.get(name).cloned().unwrap_or_else(|| "i32".into()),
        Expr::Binary { op, left, right } => {
            let l = infer_type(left, env);
            let r = infer_type(right, env);
            match op {
                BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Mod => {
                    if l == "f64" || r == "f64" { "f64".into() } else { "i32".into() }
                }
                BinOp::Eq | BinOp::Neq | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => "bool".into(),
                BinOp::And | BinOp::Or => "bool".into(),
            }
        }
        Expr::Unary { op: UnaryOp::Neg, expr: e } => infer_type(e, env),
        Expr::Unary { op: UnaryOp::Not, .. } => "bool".into(),
        Expr::Call { func, .. } => {
            // Assume it returns something; default to () for now
            "()".into()
        }
        Expr::FieldAccess { .. } => "()".into(),
        Expr::Struct { name, .. } => name.clone(),
    }
}
