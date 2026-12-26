use std::path::Path;

use strum::VariantArray as _;

use super::{Format, Platform, Program};

/// `ink.exe` runs on a windows that nothing else was installed on: the C runtime is in it.
#[test]
fn windows_programs_bring_the_c_runtime() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).unwrap();
    let config: toml::Table = std::fs::read_to_string(root.join(".cargo/config.toml")).unwrap().parse().unwrap();
    let flags = &config["target"][r#"cfg(all(windows, target_env = "msvc"))"#]["rustflags"];
    let flags: Vec<_> = flags.as_array().unwrap().iter().filter_map(toml::Value::as_str).collect();
    assert!(flags.join(" ").contains("target-feature=+crt-static"), "{flags:?}");
}

/// The archive of each program and platform is at the address its crate tells binstall, and holds it under the name
/// told.
#[test]
fn what_binstall_is_told_is_what_is_made() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).unwrap();
    for program in [Program::Ink, Program::Server] {
        let manifest = std::fs::read_to_string(root.join(program.folder()).join("Cargo.toml")).unwrap();
        let manifest: toml::Table = manifest.parse().unwrap();
        assert_eq!(manifest["package"]["name"].as_str(), Some(program.package()));
        assert_eq!(manifest["bin"][0]["name"].as_str(), Some(program.name()));
        let told = &manifest["package"]["metadata"]["binstall"];
        for &platform in Platform::VARIANTS.iter().filter(|platform| platform.programs().contains(&program)) {
            let mut told = told.as_table().unwrap().clone();
            if platform.format() == Format::Zip {
                told.extend(told["overrides"]["cfg(windows)"].as_table().unwrap().clone());
            }
            let fill = |template: &toml::Value| {
                [
                    ("repo", "https://host/ink"),
                    ("version", "1.2.3"),
                    ("bin", program.name()),
                    ("target", &platform.to_string()),
                    ("archive-suffix", platform.format().suffix()),
                    ("binary-ext", platform.suffix()),
                ]
                .iter()
                .fold(template.as_str().unwrap().to_owned(), |text, (name, value)| {
                    text.replace(&format!("{{ {name} }}"), value)
                })
            };
            let address = format!("https://host/ink/releases/download/v1.2.3/{}", platform.archive(program));
            assert_eq!(fill(&told["pkg-url"]), address, "{platform}");
            let inside = format!("{}/{}{}", platform.folder(program), program.name(), platform.suffix());
            assert_eq!(fill(&told["bin-dir"]), inside, "{platform}");
            let format = match platform.format() {
                Format::Tar => "tgz",
                Format::Zip => "zip",
            };
            assert_eq!(told["pkg-fmt"].as_str(), Some(format), "{platform}");
        }
    }
}
