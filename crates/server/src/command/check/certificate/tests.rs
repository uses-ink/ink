use std::io::Write as _;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, TcpListener};
use std::process::Command;

use rustls::pki_types::pem::PemObject as _;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use rustls::{ServerConfig, ServerConnection};

use super::*;
use crate::command::check::found::Verdict;

const DAY: SignedDuration = SignedDuration::from_hours(24);

fn lasting(days: i32) -> Shown {
    let from = Timestamp::from_second(1_700_000_000).unwrap();
    Shown { name: "example.com".to_owned(), issuer: "CN=one".to_owned(), from, until: from + DAY * days }
}

#[test]
fn a_certificate_is_a_warning_once_its_renewal_is_overdue_by_its_own_life() {
    for (days, left) in [(90, 20), (45, 10), (9, 2)] {
        let certificate = lasting(days);
        assert_eq!(certificate.late(), certificate.until - DAY * left, "{days}");
        let before = certificate.clone().found(certificate.late() - SignedDuration::from_secs(1));
        assert_eq!((before.verdict(), before.ends()), (Verdict::Fine, Some(certificate.until)));
        let after = certificate.clone().found(certificate.late());
        assert_eq!((after.verdict(), after.ends()), (Verdict::Odd, Some(certificate.until)));
        // What holds the certificate may be a proxy's: no program of this machine is blamed.
        let fix = after.fix().unwrap();
        assert!(fix.contains("example.com") && !fix.contains("certbot") && !fix.contains("Caddy"), "{fix}");
    }
}

fn address(host: &str, port: u16) -> Address {
    format!("https://{host}:{port}").parse().unwrap()
}

/// A server at `at` with a certificate for `name` made for this run, and what a client would have to trust to take it.
fn shown(at: impl Into<IpAddr>, name: &str) -> (u16, RootCertStore) {
    let folder = tempfile::tempdir().unwrap();
    let (key, certificate) = (folder.path().join("key"), folder.path().join("certificate"));
    let made = Command::new("openssl")
        .args(["req", "-x509", "-newkey", "ec", "-pkeyopt", "ec_paramgen_curve:prime256v1", "-nodes"])
        .args(["-subj", "/CN=ink test", "-addext", &format!("subjectAltName={name}")])
        .args(["-addext", "basicConstraints=critical,CA:FALSE", "-days", "90"])
        .arg("-keyout")
        .arg(&key)
        .arg("-out")
        .arg(&certificate)
        .output()
        .unwrap();
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
    let certificate = CertificateDer::from_pem_file(&certificate).unwrap();
    let key = PrivateKeyDer::from_pem_file(&key).unwrap();
    let mut roots = RootCertStore::empty();
    roots.add(certificate.clone()).unwrap();
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let config = ServerConfig::builder_with_provider(provider).with_safe_default_protocol_versions().unwrap();
    let config = Arc::new(config.with_no_client_auth().with_single_cert(vec![certificate], key).unwrap());
    let listener = TcpListener::bind((at.into(), 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut session = ServerConnection::new(config).unwrap();
        // A client that does not trust it ends the handshake, which is then no more to be done.
        while session.is_handshaking() && session.complete_io(&mut stream).is_ok() {}
    });
    (port, roots)
}

const PATIENCE: Duration = Duration::from_secs(3);

#[test]
fn the_days_are_read_from_the_certificate_the_server_shows() {
    let (port, roots) = shown(Ipv4Addr::LOCALHOST, "DNS:localhost");
    let read = Shown::trusted(&address("localhost", port), PATIENCE, roots).unwrap();
    assert_eq!(read.until.duration_since(read.from), DAY * 90);
    assert_eq!((read.name.as_str(), read.issuer.as_str()), ("localhost", "CN=ink test"));
    let (port, _) = shown(Ipv4Addr::LOCALHOST, "DNS:localhost");
    let refused = Shown::at(&address("localhost", port), PATIENCE).unwrap_err();
    assert!(refused.to_string().contains("certificate"), "{refused}");
}

#[test]
fn a_domain_that_is_a_number_of_either_family_is_asked_as_one() {
    let (port, roots) = shown(Ipv4Addr::LOCALHOST, "IP:127.0.0.1");
    Shown::trusted(&address("127.0.0.1", port), PATIENCE, roots).unwrap();
    let (port, roots) = shown(Ipv6Addr::LOCALHOST, "IP:::1");
    Shown::trusted(&address("[::1]", port), PATIENCE, roots).unwrap();
}

#[test]
fn the_whole_handshake_has_one_end_however_the_bytes_come() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        // The head of a long record, then a byte well within any wait for one read, for ever.
        let mut next = &[0x16, 0x03, 0x03, 0x40, 0x00][..];
        while stream.write_all(next).is_ok() {
            std::thread::sleep(Duration::from_millis(100));
            next = &[0];
        }
    });
    let failed = Shown::trusted(&address("127.0.0.1", port), Duration::from_secs(1), RootCertStore::empty());
    assert_eq!(failed.unwrap_err().kind(), ErrorKind::TimedOut);
}
