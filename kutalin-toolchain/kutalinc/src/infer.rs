use crate::ast::*;
use crate::ir::*;
use std::collections::HashMap;

/// Convert untyped AST into fully typed IR.
/// This is where type inference and borrow inference would happen.
/// For now, we perform simple literal-based type inference.
pub fn ast_to_ir(module: &Module) -> IRModule {
    let mut includes = Vec::new();
    for inc in &module.includes {
        let path_str = inc.path.join("::").replace("system", "std");
        includes.push(path_str);
    }

    let mut globals = Vec::new();
    let mut functions = Vec::new();
    let mut classes = Vec::new();

    // First pass: collect class field types from their initializers (needed for struct expressions)
    let mut class_fields: HashMap<String, Vec<(String, String)>> = HashMap::new();
    for item in &module.items {
        if let Item::Class { name, fields } = item {
            let mut field_tys = Vec::new();
            for f in fields {
                let ty = infer_expr_type(&f.init);
                field_tys.push((f.name.clone(), ty));
            }
            class_fields.insert(name.clone(), field_tys.clone());
            classes.push(IRClass { name: name.clone(), fields: field_tys });
        }
    }

    // Second pass: process top-level items
    for item in &module.items {
        match item {
            Item::Let { name, init } => {
                let ty = infer_expr_type(init);
                let init_ir = expr_to_ir(init, &HashMap::new(), &class_fields);
                globals.push(IRGlobal { name: name.clone(), ty, init: init_ir });
            }
            Item::Fun { name, params, body } => {
                // In this simple version, we treat all params as generic type "()" (unknown)
                // and rely on rustc to infer from usage. This is not ideal, but works for demo.
                let mut ir_params = Vec::new();
                for p in params {
                    ir_params.push((p.name.clone(), "()".to_string()));
                }
                // Infer return type from last expression or return statement? We'll set as "()" for now.
                let ret_ty = "()".to_string();
                let mut ir_body = Vec::new();
                let mut env: HashMap<String, String> = HashMap::new();
                for (name, _) in &ir_params {
                    env.insert(name.clone(), "()".to_string());
                }
                for stmt in &body.stmts {
                    ir_body.push(stmt_to_ir(stmt, &mut env, &class_fields));
                }
                functions.push(IRFunction { name: name.clone(), params: ir_params, ret_ty, body: ir_body });
            }
            Item::Class { .. } => {} // already handled
        }
    }

    IRModule { includes, globals, functions, classes }
}

fn infer_expr_type(expr: &Expr) -> String {
    match expr {
        Expr::IntLiteral(_) => "i32".into(),
        Expr::FloatLiteral(_) => "f64".into(),
        Expr::StringLiteral(_) => "String".into(),
        Expr::CharLiteral(_) => "char".into(),
        Expr::BoolLiteral(_) => "bool".into(),
        Expr::Var(name) => {
            // Without context we can't know, default to i32
            "i32".into()
        }
        Expr::Binary { op, left, right } => {
            let l = infer_expr_type(left);
            let r = infer_expr_type(right);
            match op {
                BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Mod => {
                    if l == "f64" || r == "f64" { "f64".into() } else { "i32".into() }
                }
                BinOp::Eq | BinOp::Neq | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => "bool".into(),
                BinOp::And | BinOp::Or => "bool".into(),
            }
        }
        Expr::Unary { op: UnaryOp::Neg, expr: e } => infer_expr_type(e),
        Expr::Unary { op: UnaryOp::Not, .. } => "bool".into(),
        Expr::Call { func, .. } => {
            // Assume returns () for now
            "()".into()
        }
        Expr::FieldAccess { .. } => "()".into(),
        Expr::Struct { name, .. } => name.clone(),
    }
}

fn expr_to_ir(expr: &Expr, env: &HashMap<String, String>, class_fields: &HashMap<String, Vec<(String, String)>>) -> IRExpr {
    match expr {
        Expr::IntLiteral(n) => IRExpr::IntLiteral(*n),
        Expr::FloatLiteral(f) => IRExpr::FloatLiteral(*f),
        Expr::StringLiteral(s) => IRExpr::StringLiteral(s.clone()),
        Expr::CharLiteral(c) => IRExpr::CharLiteral(*c),
        Expr::BoolLiteral(b) => IRExpr::BoolLiteral(*b),
        Expr::Var(name) => IRExpr::Var(name.clone()),
        Expr::Binary { op, left, right } => {
            let op_str = match op {
                BinOp::Add => "+", BinOp::Sub => "-", BinOp::Mul => "*", BinOp::Div => "/",
                BinOp::Mod => "%", BinOp::Eq => "==", BinOp::Neq => "!=", BinOp::Lt => "<",
                BinOp::Le => "<=", BinOp::Gt => ">", BinOp::Ge => ">=",
                BinOp::And => "&&", BinOp::Or => "||",
            };
            IRExpr::Binary {
                op: op_str.to_string(),
                left: Box::new(expr_to_ir(left, env, class_fields)),
                right: Box::new(expr_to_ir(right, env, class_fields)),
            }
        }
        Expr::Unary { op, expr } => {
            let op_str = match op {
                UnaryOp::Neg => "-", UnaryOp::Not => "!",
            };
            IRExpr::Unary { op: op_str.to_string(), expr: Box::new(expr_to_ir(expr, env, class_fields)) }
        }
        Expr::Call { func, args } => {
            let ir_args = args.iter().map(|a| expr_to_ir(a, env, class_fields)).collect();
            IRExpr::Call { func: func.clone(), args: ir_args }
        }
        Expr::FieldAccess { object, field } => {
            IRExpr::FieldAccess { object: object.clone(), field: field.clone() }
        }
        Expr::Struct { name, fields } => {
            let ir_fields = fields.iter().map(|(n, v)| (n.clone(), expr_to_ir(v, env, class_fields))).collect();
            IRExpr::Struct { name: name.clone(), fields: ir_fields }
        }
    }
}

fn stmt_to_ir(stmt: &Stmt, env: &mut HashMap<String, String>, class_fields: &HashMap<String, Vec<(String, String)>>) -> IRStmt {
    match stmt {
        Stmt::Let { name, init } => {
            let ty = infer_expr_type(init);
            let init_ir = expr_to_ir(init, env, class_fields);
            env.insert(name.clone(), ty.clone());
            IRStmt::Let { name: name.clone(), ty, init: init_ir }
        }
        Stmt::Expr(e) => IRStmt::Expr(expr_to_ir(e, env, class_fields)),
        Stmt::Return(Some(e)) => IRStmt::Return(Some(expr_to_ir(e, env, class_fields))),
        Stmt::Return(None) => IRStmt::Return(None),
        Stmt::If { cond, then_body, else_body } => {
            let cond_ir = expr_to_ir(cond, env, class_fields);
            let mut then_ir = Vec::new();
            let mut then_env = env.clone();
            for st in &then_body.stmts {
                then_ir.push(stmt_to_ir(st, &mut then_env, class_fields));
            }
            let else_ir = else_body.as_ref().map(|eb| {
                let mut else_env = env.clone();
                eb.stmts.iter().map(|st| stmt_to_ir(st, &mut else_env, class_fields)).collect::<Vec<_>>()
            });
            IRStmt::If { cond: cond_ir, then_body: then_ir, else_body: else_ir }
        }
        Stmt::While { cond, body } => {
            let cond_ir = expr_to_ir(cond, env, class_fields);
            let mut body_ir = Vec::new();
            let mut body_env = env.clone();
            for st in &body.stmts {
                body_ir.push(stmt_to_ir(st, &mut body_env, class_fields));
            }
            IRStmt::While { cond: cond_ir, body: body_ir }
        }
        Stmt::Assign { target, value } => {
            let value_ir = expr_to_ir(value, env, class_fields);
            let target_ir = match target {
                AssignTarget::Var(name) => IRAssignTarget::Var(name.clone()),
                AssignTarget::FieldAccess { object, field } => IRAssignTarget::FieldAccess { object: object.clone(), field: field.clone() },
            };
            IRStmt::Assign { target: target_ir, value: value_ir }
        }
    }
}
