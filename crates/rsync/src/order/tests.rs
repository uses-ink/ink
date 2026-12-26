use super::{Asked, Delete, Order};
use crate::Error;
use crate::terms::Able;

fn read(line: &str) -> Result<Order, Error> {
    let words: Vec<String> = line.split(' ').map(str::to_owned).collect();
    match Order::read(&words) {
        Ok(Asked::Order(order)) => Ok(order),
        Ok(Asked::Later) => panic!("{line} says it all"),
        Err(error) => Err((*error).clone()),
    }
}

#[test]
fn what_a_client_types_is_an_order() {
    let order = read("--server -vlogDtprze.iLsfxCIvu --log-format=%i --delete --partial-dir .p . /notes/").unwrap();
    assert_eq!((order.to.as_str(), order.able), ("/notes/", Able::all()));
    assert_eq!(order.delete, Some(Delete { first: false, excluded: false, anyway: false }));
    assert!(order.squeezed && order.fields.deep && order.fields.owner && order.fields.specials && !order.dry);
    assert_eq!(read("--server -re.iLsfxCIvu .").unwrap().to, "");
    assert!(read("--server -nr --delete-before . /").unwrap().delete.unwrap().first);
}

#[test]
fn every_way_to_ask_for_deleting_is_one_and_an_option_can_be_taken_back() {
    for way in ["before", "during", "delay", "after", "excluded"] {
        assert!(read(&format!("--server -r --delete-{way} . /")).unwrap().delete.is_some(), "{way}");
    }
    let fields = |words: &str| read(&format!("--server {words} . /")).unwrap().fields;
    assert!(!fields("-r --no-r").deep && !fields("-l").deep);
    assert_eq!(read("--server -r"), Err(Error::Places));
    assert!(!fields("-l").specials && !fields("-l").visits && fields("-U").visits);
    assert!(fields("-D").specials && !fields("-D --no-specials").specials && fields("--specials").specials);
}

#[test]
fn what_changes_nothing_for_a_site_is_let_be() {
    let order = read("--server -rz --compress-level=0 --modify-window=2 --delay-updates --usermap=*:x . /").unwrap();
    assert!(order.squeezed && order.loose);
    assert_eq!(order.skip.window, 2);
    assert!(!read("--server -rz --compress-level=-1 . /").unwrap().loose);
}

#[test]
fn what_ink_cannot_honour_is_refused_by_name() {
    for (line, name) in [
        ("--server -rH . /", "-H"),
        ("--server -r --link-dest ../old . /", "--link-dest"),
        ("--server -r --append . /", "--append"),
        ("--server -r --backup-dir x . /", "--backup-dir"),
        ("--server -r --remove-source-files . /", "--remove-source-files"),
        ("--server -r --max-delete=3 . /", "--max-delete"),
    ] {
        assert_eq!(read(line), Err(Error::Option { option: name.to_owned() }), "{line}");
    }
    assert_eq!(read("--server --sender -r . /"), Err(Error::Sends));
    assert_eq!(read("-r . /"), Err(Error::Local));
    assert_eq!(read("--server -r . a b"), Err(Error::Places));
}

#[test]
fn an_old_client_sends_no_rules_when_it_deletes_what_they_leave_out() {
    let ruled = |line: &str| [28, 29].map(|version| read(line).unwrap().ruled(version));
    assert_eq!(ruled("--server -r --delete . /"), [true, true]);
    assert_eq!(ruled("--server -r --delete-excluded . /"), [false, true]);
    assert_eq!(ruled("--server -rm --delete-excluded . /"), [true, true]);
    assert_eq!(ruled("--server -r . /"), [false, false]);
}

#[test]
fn words_kept_from_the_shell_come_later() {
    assert_eq!(Order::read(&["--server".into(), "-se.LsfxCIvu".into()]).unwrap(), Asked::Later);
}
