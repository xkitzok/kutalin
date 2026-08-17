use kutalinc::{parser::Parser, infer::ast_to_ir, codegen::generate_rust};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use anyhow::Result;

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 || args[1] != "build" {
        eprintln!("Usage: kutalinc build <file.ku> [--out-dir <dir>]");
        return Ok(());
    }

    let input_path = &args[2];
    let mut out_dir = PathBuf::from("target");
    // Simple arg parsing for --out-dir
    if let Some(pos) = args.iter().position(|s| s == "--out-dir") {
        if pos + 1 < args.len() {
            out_dir = PathBuf::from(&args[pos + 1]);
        }
    }

    let source = fs::read_to_string(input_path)?;
    let mut parser = Parser::new(&source);
    let ast = parser.parse_module()
        .map_err(|e| anyhow::anyhow!("Parse error: {}", e))?;

    // Convert to IR
    let ir = ast_to_ir(&ast);

    // Ensure target/kvm and target/rs directories exist
    let kvm_dir = out_dir.join("kvm");
    let rs_dir = out_dir.join("rs");
    fs::create_dir_all(&kvm_dir)?;
    fs::create_dir_all(&rs_dir)?;

    // Write .kvm (as JSON for now)
    let file_stem = Path::new(input_path).file_stem().unwrap().to_str().unwrap();
    let kvm_path = kvm_dir.join(format!("{}.kvm", file_stem));
    let kvm_json = serde_json::to_string_pretty(&ir)?;
    fs::write(&kvm_path, kvm_json)?;

    // Read it back (to simulate separate backend)
    let ir_from_disk: kutalinc::ir::IRModule = serde_json::from_str(&fs::read_to_string(&kvm_path)?)?;

    // Generate Rust code
    let rust_code = generate_rust(&ir_from_disk);

    // Write .rs
    let rs_path = rs_dir.join(format!("{}.rs", file_stem));
    fs::write(&rs_path, rust_code)?;

    // Print paths for debugging
    eprintln!("KVM written to {}", kvm_path.display());
    eprintln!("Rust written to {}", rs_path.display());

    Ok(())
}
