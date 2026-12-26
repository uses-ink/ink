use camino::Utf8PathBuf;
use landlock::ABI;
use model::Confine;

use super::super::Reach;
use super::denied;

/// The folder of a server, as `folder.md` of the architecture draws it: a build is given what `press` names of it.
#[test]
fn a_builder_reaches_one_writers_folder_site_and_pictures_and_nothing_else_there() {
    let temp = tempfile::tempdir().unwrap();
    let root = Utf8PathBuf::from_path_buf(temp.path().to_owned()).unwrap();
    let others = [
        "secret",
        "host_key",
        "keys/a",
        "writers/wren/about",
        "writers/wren/reads",
        "writers/wren/domain",
        "writers/wren/aside/a",
        "writers/wren/repo/HEAD",
        "writers/robin/about",
        "writers/robin/folder/a",
        "scratch/writers/wren/uploads/a",
        "scratch/writers/wren/undo/kept/a",
        "scratch/builds/wren/incoming/a",
        "scratch/builds/robin/site/pack",
        "scratch/builds/robin/cache/a",
        "scratch/home/pack",
        "scratch/due/robin",
    ];
    let own = ["writers/wren/folder/a", "scratch/builds/wren/site/pack", "scratch/builds/wren/cache/a"];
    for file in others.iter().chain(&own) {
        std::fs::create_dir_all(root.join(file).parent().unwrap()).unwrap();
        std::fs::write(root.join(file), "x").unwrap();
    }
    let thread = std::thread::spawn(move || {
        let made = root.join("scratch/builds/wren");
        let reach =
            Reach { read: vec![root.join("writers/wren/folder")], write: vec![made.join("cache"), made.join("site")] };
        assert!(reach.within(Confine::Full, ABI::V10).unwrap().is_empty());
        for file in others {
            denied(std::fs::read(root.join(file)));
            denied(std::fs::write(root.join(file), "y"));
            denied(std::fs::read_dir(root.join(file).parent().unwrap()));
            denied(std::fs::rename(root.join(file), made.join("site/theirs")));
        }
        for file in own {
            assert_eq!(std::fs::read(root.join(file)).unwrap(), b"x");
        }
        denied(std::fs::write(root.join(own[0]), "y"));
        denied(std::fs::read_dir(root.join("writers")));
        denied(std::fs::read_dir(made));
    });
    thread.join().unwrap();
}
