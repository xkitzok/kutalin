# Kutalin
**Kutalin** (.kt) is a wrapper around `rustc` to provide a cleaner, more readable, C-like, easier, familiar syntax upon **Rust**.

# Ok, why should i choose kutalin over rust?
**Kutalin** provides a much more efficient incremental query-based compiling system called **Salsa**, and a package manager wrapped around `cargo` called `kut`, and a build system called `kutalinc`, oh and also type, class, integer inference.

# How do i get started, then?
First, download and then compile with:
```
cargo build --release
```
Second, set it as $PATH with:
```
sudo cp target/release/kut /bin && sudo cp target/release/kutalinc /bin
```
Third, type ```kut new project``` into the terminal, and done! (Replace **project** with **your own project name**)
