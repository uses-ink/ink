use model::math::Notation;

use crate::latex::names as latex;
use crate::read;
use crate::typst::names as typst;

#[test]
fn every_command_can_be_used() {
    for name in latex() {
        let uses = [
            format!("\\{name}"),
            format!("\\{name} x"),
            format!("\\sum\\{name}"),
            format!("\\{name}{{x}}{{x}}"),
            format!("\\{name}{{1em}}{{1em}}{{1em}}"),
            format!("\\{name}{{red}}{{red}}{{x}}"),
            format!("\\{name}{{}}{{}}{{}}{{}}{{x}}{{x}}"),
            format!("\\{name} ( "),
            format!("\\{name}(x\\right)"),
            format!("\\left(x\\{name}|x\\right)"),
            format!("\\{name}{{matrix}}x\\end{{matrix}}"),
            format!("\\{name} x\\endgroup"),
            format!("\\begin{{matrix}}\\{name}\\end{{matrix}}"),
        ];
        let read = uses.iter().any(|text| read(Notation::Latex, text, 32).is_ok());
        assert!(read || ["right", "end", "endgroup"].contains(&name), "{name}");
    }
}

#[test]
fn every_name_can_be_used() {
    for name in typst() {
        let uses = [
            name.to_owned(),
            format!("{name}(x)"),
            format!("{name}(x, y)"),
            format!("{name}(x, hat)"),
            format!("{name}(\"relation\", x)"),
            format!("{name}(|)"),
        ];
        assert!(uses.iter().any(|text| read(Notation::Typst, text, 32).is_ok()), "{name}");
    }
}

#[test]
fn every_symbol_of_typst_is_a_name() {
    let mut count = 0;
    for (name, binding) in codex::SYM.iter() {
        let codex::Def::Symbol(symbol) = binding.def else { continue };
        for (modifiers, ..) in symbol.variants() {
            let modifiers = modifiers.as_str();
            let full = if modifiers.is_empty() { name.to_owned() } else { format!("{name}.{modifiers}") };
            let read = read(Notation::Typst, &full, 32);
            assert!(read.is_ok(), "{full}: {read:?}");
            count += 1;
        }
    }
    assert!(count > 1000, "{count}");
}
