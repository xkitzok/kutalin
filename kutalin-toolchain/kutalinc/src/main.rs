use kutalinc::{lexer::Lexer, parser::Parser, codegen};
use std::env;
use std::fs;

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 || args[1] != "build" {
        eprintln!("Usage: kutalinc build <file.kt>");
        return Ok(());
    }
    let input_path = &args[2];
    let source = fs::read_to_string(input_path)?;
    let mut parser = Parser::new(&source);
    let ast = parser.parse_module()
        .map_err(|e| anyhow::anyhow!("Parse error: {}", e))?;
    let rust_code = codegen::generate_rust(&ast);
    println!("{}", rust_code);
    Ok(())
}
