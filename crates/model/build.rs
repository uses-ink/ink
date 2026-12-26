//! `include_dir!` does not tell cargo what it read, so a file added to `codes/` would be missing until something else
//! changed.

fn main() {
    println!("cargo::rerun-if-changed=codes");
}
