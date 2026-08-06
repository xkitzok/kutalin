use crate::ast::*;

pub fn generate_rust(module: &Module) -> String {
    let mut out = String::new();

    // includes -> use
    for inc in &module.includes {
        let path_str = inc.path.join("::");
        let rust_path = path_str.replace("system", "std");
        out.push_str(&format!("use {};\n", rust_path));
    }

    // classes -> structs
    for item in &module.items {
        if let Item::Class { name, fields } = item {
            out.push_str(&format!("#[derive(Debug, Clone)]\npub struct {} {{\n", name));
            for f in fields {
                out.push_str(&format!("    pub {}: i32,\n", f.name));
            }
            out.push_str("}\n\n");
        }
    }

    let mut main_body = String::new();
    let mut other_fns = String::new();
    let mut globals = vec![];

    for item in &module.items {
        match item {
            Item::Let { name, init } => {
                globals.push((name.clone(), init.clone()));
            }
            Item::Fun { name, params, body } if name == "main" => {
                // build main body from statements
                for stmt in &body.stmts {
                    main_body.push_str(&format!("    {}\n", stmt_to_rust(stmt, true)));
                }
            }
            Item::Fun { name, params, body } => {
                other_fns.push_str(&format!("fn {}(", name));
                let param_strs: Vec<String> = params.iter()
                    .map(|p| format!("{}: ()", p.name))
                    .collect();
                other_fns.push_str(&param_strs.join(", "));
                other_fns.push_str(") {\n");
                for stmt in &body.stmts {
                    other_fns.push_str(&format!("    {}\n", stmt_to_rust(stmt, false)));
                }
                other_fns.push_str("}\n");
            }
            _ => {}
        }
    }

    out.push_str(&other_fns);
    out.push_str("fn main() {\n");

    // global let bindings at the start of main
    for (name, init) in &globals {
        let rust_expr = expr_to_rust(init);
        let ty = infer_rust_type(init);
        if ty == "String" && matches!(init, Expr::StringLiteral(_)) {
            out.push_str(&format!("    let {} : String = {}.to_string();\n", name, rust_expr));
        } else {
            out.push_str(&format!("    let {} : {} = {};\n", name, ty, rust_expr));
        }
    }

    out.push_str(&main_body);
    out.push_str("}\n");
    out
}

fn infer_rust_type(expr: &Expr) -> &'static str {
    match expr {
        Expr::IntLiteral(_) => "i32",
        Expr::FloatLiteral(_) => "f64",
        Expr::StringLiteral(_) => "String",
        Expr::CharLiteral(_) => "char",
        Expr::BoolLiteral(_) => "bool",
        _ => "()",
    }
}

fn expr_to_rust(e: &Expr) -> String {
    match e {
        Expr::IntLiteral(n) => n.to_string(),
        Expr::FloatLiteral(f) => format!("{:.1}f64", f),
        Expr::StringLiteral(s) => format!("\"{}\"", s),
        Expr::CharLiteral(c) => format!("'{}'", c),
        Expr::BoolLiteral(b) => b.to_string(),
        Expr::Var(name) => name.clone(),
        Expr::Binary { op, left, right } => {
            let op_str = match op {
                BinOp::Add => "+", BinOp::Sub => "-", BinOp::Mul => "*", BinOp::Div => "/",
                BinOp::Mod => "%", BinOp::Eq => "==", BinOp::Neq => "!=", BinOp::Lt => "<",
                BinOp::Le => "<=", BinOp::Gt => ">", BinOp::Ge => ">=",
                BinOp::And => "&&", BinOp::Or => "||",
            };
            format!("({} {} {})", expr_to_rust(left), op_str, expr_to_rust(right))
        }
        Expr::Unary { op: UnaryOp::Neg, expr } => format!("-{}", expr_to_rust(expr)),
        Expr::Unary { op: UnaryOp::Not, expr } => format!("!{}", expr_to_rust(expr)),
        Expr::Call { func, args } => {
            // Special handling for built-in print
            if func == "print" {
                let mut format_str = String::new();
                let mut values = vec![];
                for arg in args {
                    let arg_rust = expr_to_rust(arg);
                    // guess format placeholder
                    format_str.push_str("{}");
                    values.push(arg_rust);
                }
                if values.is_empty() {
                    return "println!()".to_string();
                } else {
                    return format!("println!(\"{}\", {})", format_str, values.join(", "));
                }
            }
            let args_str: Vec<String> = args.iter().map(expr_to_rust).collect();
            format!("{}({})", func, args_str.join(", "))
        }
        Expr::FieldAccess { object, field } => format!("{}.{}", object, field),
        Expr::Struct { name, fields } => {
            let fields_str: Vec<String> = fields.iter()
                .map(|(n, v)| format!("{}: {}", n, expr_to_rust(v)))
                .collect();
            format!("{} {{ {} }}", name, fields_str.join(", "))
        }
    }
}

fn stmt_to_rust(stmt: &Stmt, in_main: bool) -> String {
    match stmt {
        Stmt::Let { name, init } => {
            let rust_expr = expr_to_rust(init);
            let ty = infer_rust_type(init);
            if ty == "String" && matches!(init, Expr::StringLiteral(_)) {
                format!("let {} : String = {}.to_string();", name, rust_expr)
            } else {
                format!("let {} : {} = {};", name, ty, rust_expr)
            }
        }
        Stmt::Expr(e) => format!("{};", expr_to_rust(e)),
        Stmt::Return(Some(e)) => {
            if in_main {
                format!("std::process::exit({});", expr_to_rust(e))
            } else {
                format!("return {};", expr_to_rust(e))
            }
        }
        Stmt::Return(None) => "return;".into(),
        Stmt::If { cond, then_body, else_body } => {
            let mut s = format!("if {} {{\n", expr_to_rust(cond));
            for st in &then_body.stmts { s.push_str(&format!("    {}\n", stmt_to_rust(st, in_main))); }
            s.push('}');
            if let Some(else_b) = else_body {
                s.push_str(" else {\n");
                for st in &else_b.stmts { s.push_str(&format!("    {}\n", stmt_to_rust(st, in_main))); }
                s.push('}');
            }
            s
        }
        Stmt::While { cond, body } => {
            let mut s = format!("while {} {{\n", expr_to_rust(cond));
            for st in &body.stmts { s.push_str(&format!("    {}\n", stmt_to_rust(st, in_main))); }
            s.push('}');
            s
        }
        Stmt::Assign { target, value } => match target {
            AssignTarget::Var(name) => format!("{} = {};", name, expr_to_rust(value)),
            AssignTarget::FieldAccess { object, field } => format!("{}.{} = {};", object, field, expr_to_rust(value)),
        },
    }
}
