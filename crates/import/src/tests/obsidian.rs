use super::{carried, texts};
use crate::Engine;

#[test]
fn a_vault_of_obsidian_becomes_a_folder() {
    let note = concat!(
        "---\naliases: [Peaks]\ntags: walks\ncssclass: x\n---\n",
        "[[Lake]] [[lake#Cold water|it]] [[#Up]] ![[a b.png|300]] ![[Lake]] [[nowhere]] ![[a b.png|2 kids]]\n\n",
        "==loud== a == b %%secret\n\nstill%% `[[Lake]] ==x==` $a == b == c$\n\n",
        "| a |\n|---|\n| [[Lake\\|w]] |\n",
    );
    let (engine, carried) = carried(&[
        (".obsidian/app.json", "{}"),
        ("Hills/Ridge.md", note),
        ("Lake.md", "[[Peaks]] [r](Hills/Ridge.md)\n"),
        ("files/a b.png", "png"),
    ]);
    assert_eq!(engine, Engine::Obsidian);
    let texts = texts(&carried);
    let ridge = texts["Hills/Ridge.md"];
    let expected = concat!(
        "[Lake](/Lake.md) [it](/Lake.md#cold-water) [#Up](#up) ![](/files/a%20b.png) [Lake](/Lake.md) [[nowhere]] ![2 kids](/files/a%20b.png)\n\n",
        "**loud** a == b  `[[Lake]] ==x==` $a == b == c$\n\n",
        "| a |\n|---|\n| [w](/Lake.md) |\n",
    );
    assert_eq!(ridge, format!("---\ntags:\n- walks\n---\n\n{expected}"));
    assert_eq!(texts["Lake.md"], "[Peaks](/Hills/Ridge.md) [r](/Hills/Ridge.md)\n");
    assert_eq!(carried.keys.into_keys().collect::<Vec<_>>(), ["cssclass"]);
}
