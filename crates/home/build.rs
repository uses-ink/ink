//! `include_dir!` does not tell cargo what it read, so a page or a sample added would be missing until something else
//! changed.

fn main() {
    println!("cargo::rerun-if-changed=words");
    println!("cargo::rerun-if-changed=sample");
}
