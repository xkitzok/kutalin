use anyhow::{Context, Result};
use std::fs;
use std::env;
use std::process::Command;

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
        }
        "build" | "run" => {
            // Translate the .kt file to Rust, then use cargo
            let kt_file = "src/main.kt";
            let output = Command::new("kutalinc")
                .args(&["build", kt_file])
                .output()
                .context("failed to run kutalinc")?;
            if !output.status.success() {
                eprintln!("kutalinc error: {}", String::from_utf8_lossy(&output.stderr));
                std::process::exit(1);
            }
            let rust_code = String::from_utf8(output.stdout)?;
            // Write to a temp Cargo project and build
            let tmp_dir = format!("/tmp/kutalin_build_{}", std::process::id());
            fs::create_dir_all(format!("{}/src", &tmp_dir))?;
            fs::write(format!("{}/Cargo.toml", &tmp_dir), r#"
[package]
name = "kutalin_out"
version = "0.1.0"
edition = "2021"
"#)?;
            fs::write(format!("{}/src/main.rs", &tmp_dir), rust_code)?;
            let mut cargo = Command::new("cargo");
            cargo.args(&["run", "--manifest-path", &format!("{}/Cargo.toml", &tmp_dir)]);
            if args[1] == "build" {
                cargo.arg("--release");
            }
            cargo.status()?;
        }
        _ => eprintln!("unknown command: {}", args[1]),
    }
    Ok(())
}
