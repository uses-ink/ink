//! Posts about keys, each of which was once refused, or might be, and what ink is known not to find.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;

use super::kinds::{OPENSSH, rsa_body};
use super::{Files, Key, lines, pem, shaped};

fn coded(begins: &[u8], many: usize, seed: u64) -> String {
    STANDARD.encode(shaped(begins, many, seed))
}

pub fn files() -> Files {
    let mut all = about();
    all.extend(beside_a_mention());
    all.into_iter().map(|(name, text)| (name, text.into_bytes())).collect()
}

/// What is written about keys and is none.
fn about() -> Vec<(&'static str, String)> {
    let mention = "a private key starts with `-----BEGIN OPENSSH PRIVATE KEY-----`";
    let first = lines(&shaped(OPENSSH, 300, 2), 70);
    let first = first.lines().next().unwrap_or_default();
    let public = coded(b"\0\0\0\x0bssh-ed25519\0\0\0 ", 51, 20);
    let class = "AbstractInterruptibleBatchPreparedStatementSetter";
    let certificate = STANDARD.encode(pem("CERTIFICATE", &rsa_body()));
    let words = "Your key goes here on these lines please keep it safe and never send it";
    vec![
        ("p-placeholder.md", pem("PRIVATE KEY", "(your base64 here)")),
        ("words between the lines", pem("PRIVATE KEY", words)),
        ("p-xxxx.md", pem("PRIVATE KEY", &"x".repeat(64))),
        ("p-cut.md", pem("RSA PRIVATE KEY", "MIIEvQIBADANBg...\n...")),
        ("p-constant.md", pem("OPENSSH PRIVATE KEY", &format!("{first}\n..."))),
        ("p-both.md", format!("{mention}: never send that one. the public one:\n\nssh-ed25519 {public} me@here\n")),
        ("p-print.md", format!("{mention}. its fingerprint:\n\nSHA256:{}\n", "Ab3/".repeat(11))),
        ("p-path.md", format!("{mention}, as crates/site/src/assemble/found/key/tests/Every/case/of/it does.")),
        ("p-class.md", format!("{mention}, and Spring has {class}.")),
        ("p-url.md", format!("{mention}, see https://example.org/Docs/Keys/abcdefghijklmnopqrstuvwxyz/ABCDEF")),
        (
            "p-java.md",
            format!("key.replace(\"-----BEGIN PRIVATE KEY-----\", \"\").replace(\"-----END PRIVATE KEY-----\", \"\");\nnew {class}();\n"),
        ),
        ("p-cert.md", pem("CERTIFICATE", &rsa_body())),
        ("a certificate in base64", format!("tls.crt: {certificate}\n")),
        ("p-age.md", "an identity is `AGE-SECRET-KEY-1...` and a recipient `age1ql3z7hjy54pw3hyww5ayyfg7`.".to_owned()),
        ("p-putty.md", "a .ppk starts with PuTTY-User-Key-File-3 and has `Private-Lines: 1` in it.".to_owned()),
        (
            "putty, told of with a long word far on",
            format!("PuTTY-User-Key-File-3 has `Private-Lines: 1` in it.{}see https://example.org/{class}", " and more".repeat(40)),
        ),
        ("a public key", pem("PUBLIC KEY", &rsa_body())),
        ("the words alone", format!("PRIVATE KEY {}\n", rsa_body())),
        ("q-wg.md", format!("PrivateKey = <contents of privatekey>\nPublicKey = {}\nPrivateKey = abcdEFGH1234...=\nPrivateKey = {}=\n", coded(b"", 32, 21), "A".repeat(43))),
        ("q-wgman.md", format!("PrivateKey = {}\n", Key::WG_EXAMPLE)),
        ("q-wgfill.md", "`PrivateKey = SERVER_PRIVATE_KEY_GOES_HERE_AND_ENDS_WITH_ONE=` and `PrivateKey = YourServerPrivateKeyGoesHereAndEndsWithOne123=`".to_owned()),
        ("a variable", "let privateKey = loadTheKeyFromTheStoreAndCheckItOnce();\n".to_owned()),
        ("q-kube.md", format!("client-certificate-data: {certificate}\nclient-key-data: LS0tLS1CRUdJTiBSU0EgUFJJVkFURSBLRVktLS0tLQo...\nclient-key-data: DATA+OMITTED\ntls.key: LS0tLS1CRUdJTi...\n")),
        // Known not to be found: without its first line a key is told from nothing.
        ("nofirst.md", format!("mine:\n\n```\n{}\n-----END OPENSSH PRIVATE KEY-----\n```\n", lines(&shaped(OPENSSH, 300, 2), 70))),
        ("hi.md", "hello".to_owned()),
    ]
}

/// Much that is written in base64, after a line that names a key.
fn beside_a_mention() -> Vec<(&'static str, String)> {
    let at = "a private key starts with `-----BEGIN PRIVATE KEY-----`, keep it.\n\n";
    let dns = coded(b"\x30\x82\x01\x22\x30\x0d\x06\x09\x2a\x86\x48\x86\xf7\x0d\x01\x01\x01\x05\x00", 294, 22);
    let point = coded(b"\x30\x2a\x30\x05\x06\x03\x2b\x65\x70\x03\x21\x00", 44, 23);
    let certificate = lines(&shaped(b"\x30\x82\x03\x10\x30\x82\x01\xf8\xa0\x03\x02\x01\x02", 790, 24), 64);
    let rsa = coded(b"\0\0\0\x07ssh-rsa", 280, 25);
    let many = |line: &dyn Fn(u64) -> String| (0..150).map(line).collect::<Vec<_>>().join("\n");
    let after = |text: String| format!("{at}{text}\n");
    vec![
        ("q-dkim.md", after(format!("mail._domainkey TXT \"v=DKIM1; k=rsa; p={dns}\""))),
        ("q-spkied.md", after(format!("the public key of it is `{point}`."))),
        ("q-der.md", after(format!("a certificate with no lines around it:\n\n{certificate}"))),
        ("q-rsapub.md", after(format!("ssh-rsa {rsa} me@here"))),
        (
            "q-picture.md",
            after(format!("<img src=\"data:image/png;base64,{}\">", coded(b"\x89PNG\r\n\x1a\n", 9000, 26))),
        ),
        (
            "q-hashes.md",
            after(many(&|nth| {
                shaped(b"", 64, nth).iter().fold(String::new(), |hex, byte| hex + &format!("{byte:02x}"))
            })),
        ),
        ("q-sri.md", after(many(&|nth| format!("sha512-{}", coded(b"", 64, nth))))),
        (
            "q-paths.md",
            after(many(&|nth| {
                format!(
                    "src/lib/Very/Long/Folder/Names/that/go/on/For/A/while/until/they/are/longer/than/a/line/File{nth}"
                )
            })),
        ),
        ("q-twoconst.md", format!("{}\n{at}ssh-ed25519 {rsa}\n", pem("RSA PRIVATE KEY", "MIIEowIBAAKCAQEA...\n"))),
    ]
}
