use super::*;
use crate::command::check::found::Verdict;

fn address(text: &str) -> Address {
    text.parse().unwrap()
}

fn set(at: &[&str]) -> BTreeSet<IpAddr> {
    at.iter().map(|at| at.parse().unwrap()).collect()
}

fn resolved(bare: &[&str], under: &[&str]) -> Found {
    let (domain, name) = (address("https://example.com"), address("https://ink-check.example.com"));
    Found::resolved((&domain, &set(bare)), (&name, &set(under)))
}

#[test]
fn names_are_apart_only_when_they_share_no_address_of_either_family() {
    let apart = resolved(&["203.0.113.1", "2001:db8::1"], &["203.0.113.2", "2001:db8::2"]);
    assert!(matches!(apart, Found::Apart { .. }) && apart.verdict() == Verdict::Odd, "{apart:?}");
    for under in [["203.0.113.9", "2001:db8::1"], ["203.0.113.1", "2001:db8::9"]] {
        let near = resolved(&["203.0.113.1", "2001:db8::1"], &under);
        assert_eq!(near.verdict(), Verdict::Fine, "{near:?}");
    }
    assert_eq!(resolved(&["203.0.113.1"], &[]).verdict(), Verdict::Wrong);
}

#[test]
fn a_resolver_that_says_this_machine_is_a_hint() {
    let looped = resolved(&["127.0.1.1"], &["127.0.1.1"]);
    assert!(matches!(looped, Found::Loop { .. }) && looped.verdict() == Verdict::Hint, "{looped:?}");
}

#[test]
fn no_tls_is_a_warning_unless_only_its_own_network_reaches_the_domain() {
    let domain = address("http://blog.example.com");
    let inside = ["127.0.0.1", "10.0.0.7", "192.168.1.2", "169.254.0.9", "::1", "fd00::5", "fe80::1"];
    for at in inside {
        assert_eq!(Found::plain(&domain, &set(&[at])).verdict(), Verdict::Hint, "{at}");
    }
    for at in [&["203.0.113.1"][..], &["10.0.0.7", "2001:db8::1"], &[]] {
        assert_eq!(Found::plain(&domain, &set(at)).verdict(), Verdict::Odd, "{at:?}");
    }
}

#[test]
fn a_domain_that_is_a_number_has_no_name_under_it() {
    for domain in ["https://203.0.113.1", "https://[2001:db8::1]"] {
        let found = Found::names(&address(domain));
        assert!(matches!(found, Found::Numbered { .. }) && found.verdict() == Verdict::Hint, "{found:?}");
        assert!(!found.to_string().contains("*."), "{found}");
    }
}
