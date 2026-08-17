use anyhow::{Context, Result};
use std::env;
use std::fs;
use std::process::Command;
use std::path::Path;

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: kut <new|build|run> [args...]");
        return Ok(());
    }
    match args[1].as_str() {
        "new" => {
            let proj_name = args.get(2).context("missing project name")?;
            Command::new("cargo").args(&["new", proj_name]).status()?;
            println!("Created Kutalin project '{}'", proj_name);
            // Optionally create src/main.ku
            let src_dir = format!("{}/src", proj_name);
            fs::create_dir_all(&src_dir)?;
            fs::write(format!("{}/main.ku", src_dir), "#!include <system.io>;\nlet x = \"Hello, World\";\nfun main() {\n    print(x);\n    return 0;\n}\n")?;
        }
        "build" | "run" => {
            // Locate src/main.ku
            let ku_file = "src/main.ku";
            if !Path::new(ku_file).exists() {
                anyhow::bail!("No src/main.ku found. Run 'kut new' first.");
            }
            // Call kutalinc with output dir target
            let status = Command::new("kutalinc")
                .args(&["build", ku_file, "--out-dir", "target"])
                .status()
                .context("failed to run kutalinc")?;
            if !status.success() {
                anyhow::bail!("kutalinc failed");
            }
            // Now compile the generated .rs with cargo
            let tmp_dir = "target/kut_build";
            fs::create_dir_all(format!("{}/src", tmp_dir))?;
            // Copy generated rs to temp src/main.rs
            let rs_path = format!("target/rs/{}.rs", "main");
            let rs_content = fs::read_to_string(&rs_path)?;
            fs::write(format!("{}/src/main.rs", tmp_dir), rs_content)?;
            // Write Cargo.toml
            fs::write(format!("{}/Cargo.toml", tmp_dir), r#"
[package]
name = "kutalin_out"
version = "0.1.0"
edition = "2021"
"#)?;
            let mut cargo = Command::new("cargo");
            cargo.args(&["run", "--manifest-path", &format!("{}/Cargo.toml", tmp_dir)]);
            if args[1] == "build" {
                cargo.arg("--release");
            }
            cargo.status()?;
        }
        _ => eprintln!("unknown command: {}", args[1]),
    }
    Ok(())
}
