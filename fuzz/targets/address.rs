#![no_main]
//! Any text as a name, a link, a host or the address a browser asks for: none leads out of the folder or the site, and
//! what is read is written back the same.

#![expect(clippy::unwrap_used, reason = "a target: a panic is what it finds")]

use libfuzzer_sys::fuzz_target;
use model::{Address, Handle, Path, Place, Reference, Route};
use site::Cut;

fn inside(path: &Path) {
    assert!(path.parts().all(|part| !matches!(part, "" | "." | "..") && !part.contains('\\')), "{path}");
    assert!(!path.as_str().chars().any(char::is_control), "{path:?}");
    assert_eq!(path.as_str().parse().as_ref(), Ok(path), "a name is read back as itself");
}

fn whole(route: &Route) {
    assert!(route.href().starts_with('/') && !route.href().starts_with("//"), "{}", route.href());
    assert!(route.href().bytes().all(|byte| byte.is_ascii_graphic()), "{}", route.href());
    assert_eq!(route.as_str().parse().as_ref(), Ok(route), "a route is read back as itself");
    assert_eq!(Route::asked(route.href()).as_ref(), Some(route), "a link is followed to its route");
    inside(&route.output());
}

fuzz_target!(|texts: (&str, &str)| {
    let (text, other) = texts;
    let site: Address = "https://uses.ink".parse().unwrap();
    if let Ok(path) = text.parse::<Path>() {
        inside(&path);
        whole(&Route::kept(&path));
        whole(&Route::under(&path));
    }
    for place in [Place::typed(text), Place::shell(text)] {
        if let Ok(Place::At(path)) = place {
            inside(&path);
        }
    }
    let routes = [text.parse().ok(), Route::asked(text), site.route(text)];
    routes.iter().flatten().for_each(whole);
    if let Some(local) = site.inside(text) {
        local.route().iter().for_each(whole);
    }
    if let Ok(from) = other.parse::<Path>()
        && let Ok(Reference::Local(local)) = site.read(&from, text)
    {
        if let Some(Place::At(path)) = &local.place {
            inside(path);
        }
        local.route().iter().for_each(whole);
    }
    if let Some(handle) = site.handle(text) {
        assert!(site.under(&handle).is_some_and(|theirs| theirs.at_host(text)), "{text} is not {handle}'s");
    }
    if let Ok(handle) = text.parse::<Handle>() {
        assert_eq!(handle.to_string().parse::<Handle>().ok(), Some(handle));
    }
    if let Ok(address) = text.parse::<Address>() {
        assert!(address.to_string().parse::<Address>().is_ok(), "{address}");
    }
    if let Some(Ok(cut)) = Cut::of(text) {
        assert!(text.ends_with(cut.body) && text.contains(cut.inside));
    }
});
