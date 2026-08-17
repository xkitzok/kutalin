use crate::ir::*;

pub fn generate_rust(module: &IRModule) -> String {
    let mut out = String::new();

    // Allow warnings for now
    out.push_str("#![allow(unused_imports)]\n");
    out.push_str("#![allow(unused_parens)]\n");
    out.push_str("#![allow(dead_code)]\n\n");

    // Includes
    for inc in &module.includes {
        out.push_str(&format!("use {};\n", inc));
    }
    out.push('\n');

    // Classes → structs
    for class in &module.classes {
        out.push_str(&format!("#[derive(Debug, Clone)]\npub struct {} {{\n", class.name));
        for (fname, fty) in &class.fields {
            out.push_str(&format!("    pub {}: {},\n", fname, fty));
        }
        out.push_str("}\n\n");
    }

    // Separate main function and other functions
    let mut main_body = Vec::new();
    let mut other_functions = Vec::new();

    for func in &module.functions {
        if func.name == "main" {
            main_body = func.body.clone();
        } else {
            other_functions.push(func);
        }
    }

    // Generate other functions
    for func in &other_functions {
        out.push_str(&format!("fn {}(", func.name));
        let param_strs: Vec<String> = func.params.iter()
            .map(|(name, ty)| format!("{}: {}", name, ty))
            .collect();
        out.push_str(&param_strs.join(", "));
        out.push_str(&format!(") -> {} {{\n", func.ret_ty));
        for stmt in &func.body {
            out.push_str(&format!("    {}\n", stmt_to_rust(stmt, false)));
        }
        out.push_str("}\n\n");
    }

    // Generate main function with globals
    out.push_str("fn main() {\n");
    for global in &module.globals {
        let init_rust = expr_to_rust(&global.init);
        if global.ty == "String" && matches!(global.init, IRExpr::StringLiteral(_)) {
            out.push_str(&format!("    let {} : String = {}.to_string();\n", global.name, init_rust));
        } else {
            out.push_str(&format!("    let {} : {} = {};\n", global.name, global.ty, init_rust));
        }
    }
    for stmt in &main_body {
        out.push_str(&format!("    {}\n", stmt_to_rust(stmt, true)));
    }
    out.push_str("}\n");

    out
}

fn expr_to_rust(expr: &IRExpr) -> String {
    match expr {
        IRExpr::IntLiteral(n) => n.to_string(),
        IRExpr::FloatLiteral(f) => format!("{:.1}f64", f),
        IRExpr::StringLiteral(s) => format!("\"{}\"", s),
        IRExpr::CharLiteral(c) => format!("'{}'", c),
        IRExpr::BoolLiteral(b) => b.to_string(),
        IRExpr::Var(name) => name.clone(),
        IRExpr::Binary { op, left, right } => {
            format!("({} {} {})", expr_to_rust(left), op, expr_to_rust(right))
        }
        IRExpr::Unary { op, expr } => {
            format!("{}{}", op, expr_to_rust(expr))
        }
        IRExpr::Call { func, args } => {
            if func == "print" {
                let mut fmt_parts = Vec::new();
                let mut values = Vec::new();
                for arg in args {
                    fmt_parts.push("{}");
                    values.push(expr_to_rust(arg));
                }
                if values.is_empty() {
                    return "println!()".to_string();
                } else {
                    return format!("println!(\"{}\", {})", fmt_parts.join(""), values.join(", "));
                }
            }
            let args_rust: Vec<String> = args.iter().map(expr_to_rust).collect();
            format!("{}({})", func, args_rust.join(", "))
        }
        IRExpr::FieldAccess { object, field } => format!("{}.{}", object, field),
        IRExpr::Struct { name, fields } => {
            let fields_rust: Vec<String> = fields.iter()
                .map(|(n, v)| format!("{}: {}", n, expr_to_rust(v)))
                .collect();
            format!("{} {{ {} }}", name, fields_rust.join(", "))
        }
    }
}

fn stmt_to_rust(stmt: &IRStmt, in_main: bool) -> String {
    match stmt {
        IRStmt::Let { name, ty, init } => {
            let init_rust = expr_to_rust(init);
            if ty == "String" && matches!(init, IRExpr::StringLiteral(_)) {
                format!("let {} : String = {}.to_string();", name, init_rust)
            } else {
                format!("let {} : {} = {};", name, ty, init_rust)
            }
        }
        IRStmt::Expr(e) => format!("{};", expr_to_rust(e)),
        IRStmt::Return(Some(e)) => {
            if in_main {
                // In main, a return with value becomes std::process::exit(value)
                format!("std::process::exit({});", expr_to_rust(e))
            } else {
                format!("return {};", expr_to_rust(e))
            }
        }
        IRStmt::Return(None) => {
            if in_main {
                "std::process::exit(0);".to_string()
            } else {
                "return;".to_string()
            }
        }
        IRStmt::If { cond, then_body, else_body } => {
            let mut s = format!("if {} {{\n", expr_to_rust(cond));
            for st in then_body {
                s.push_str(&format!("    {}\n", stmt_to_rust(st, in_main)));
            }
            s.push('}');
            if let Some(else_stmts) = else_body {
                s.push_str(" else {\n");
                for st in else_stmts {
                    s.push_str(&format!("    {}\n", stmt_to_rust(st, in_main)));
                }
                s.push('}');
            }
            s
        }
        IRStmt::While { cond, body } => {
            let mut s = format!("while {} {{\n", expr_to_rust(cond));
            for st in body {
                s.push_str(&format!("    {}\n", stmt_to_rust(st, in_main)));
            }
            s.push('}');
            s
        }
        IRStmt::Assign { target, value } => {
            let target_str = match target {
                IRAssignTarget::Var(name) => name.clone(),
                IRAssignTarget::FieldAccess { object, field } => format!("{}.{}", object, field),
            };
            format!("{} = {};", target_str, expr_to_rust(value))
        }
    }
}
