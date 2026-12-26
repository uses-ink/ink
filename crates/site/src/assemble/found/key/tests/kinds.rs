//! The kinds of key, each as its own program writes it.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;

use super::{lines, pem, shaped};

pub const OPENSSH: &[u8] = b"openssh-key-v1\0\0\0\0\x04none\0\0\0\x04none";
const SEALED: &[u8] = b"\x2a\x86\x48\x86\xf7\x0d\x01\x05\x0d";

fn pkcs8(begins: &[u8], many: usize) -> String {
    pem("PRIVATE KEY", &lines(&shaped(begins, many, 3), 64))
}

fn sealed(many: usize, head: &[u8]) -> String {
    pem("ENCRYPTED PRIVATE KEY", &lines(&shaped(&[head, SEALED].concat(), many, 4), 64))
}

pub fn rsa_body() -> String {
    lines(&shaped(&[0x30, 0x82, 0x04, 0xa4, 0x02, 0x01, 0x00], 1190, 1), 64)
}

pub fn rsa() -> String {
    pem("PRIVATE KEY", &rsa_body())
}

pub fn ed25519() -> String {
    pkcs8(&[0x30, 0x2e, 0x02, 0x01, 0x00, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70], 48)
}

pub fn openssh() -> String {
    pem("OPENSSH PRIVATE KEY", &lines(&shaped(OPENSSH, 400, 2), 70))
}

pub fn age() -> String {
    format!("AGE-SECRET-KEY-1{}", &"QPZRY9X8".repeat(8)[..58])
}

fn pgp(begins: &[u8]) -> String {
    pem("PGP PRIVATE KEY BLOCK", &format!("\n{}\n=Ab3d", lines(&shaped(begins, 390, 5), 64)))
}

/// A `PuTTY` file with so many private bytes.
pub fn putty(private: usize) -> String {
    let private = lines(&shaped(&[0, 0, 0, 32], private, 6), 64);
    let public = lines(&shaped(&[0, 0, 0, 11], 51, 7), 64);
    format!(
        "PuTTY-User-Key-File-3: ssh-ed25519\nEncryption: none\nPublic-Lines: {}\n{public}\nPrivate-Lines: {}\n{private}\n",
        public.lines().count(),
        private.lines().count()
    )
}

pub fn ssh2(begins: &[u8]) -> String {
    let body = lines(&shaped(begins, 300, 8), 70);
    format!(
        "---- BEGIN SSH2 ENCRYPTED PRIVATE KEY ----\nComment: \"made here\"\n{body}\n---- END SSH2 ENCRYPTED PRIVATE KEY ----\n"
    )
}

/// Each kind that a program makes, under the name it was tried by.
pub fn all() -> Vec<(&'static str, String)> {
    let ec = |many: u8| {
        pem(
            "EC PRIVATE KEY",
            &lines(&shaped(&[0x30, 0x81, many, 0x02, 0x01, 0x01, 0x04], usize::from(many) + 3, 9), 64),
        )
    };
    let curve = |last: u8, long: u8, many: usize| {
        pkcs8(&[0x30, long, 0x02, 0x01, 0x00, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, last], many)
    };
    let raw = |label: &str, many: usize, seed: u64| pem(label, &lines(&shaped(b"", many, seed), 64));
    let cosign = STANDARD
        .encode(format!("{{\"kdf\":{{\"name\":\"scrypt\",\"salt\":\"{}\"}}}}", lines(&shaped(b"", 120, 10), 400)));
    let cosign: Vec<String> =
        cosign.as_bytes().chunks(64).map(|line| String::from_utf8_lossy(line).into_owned()).collect();
    vec![
        ("openssh.txt", openssh()),
        ("pkcs8.txt", ed25519()),
        ("rsa", pem("RSA PRIVATE KEY", &rsa_body())),
        ("rsaold.txt", pem("RSA PRIVATE KEY", &rsa_body())),
        ("k-p256.txt", ec(0x87)),
        ("k-p384.txt", ec(0xb6)),
        ("k-p521.txt", ec(0xee)),
        ("k-x25519.txt", curve(0x6e, 0x2e, 48)),
        ("k-ed448.txt", curve(0x71, 0x47, 73)),
        ("k-sealed.txt", sealed(166, &[0x30, 0x81, 0xa3, 0x30, 0x5f, 0x06, 0x09])),
        ("k-scrypt.txt", sealed(1300, &[0x30, 0x82, 0x05, 0x0f, 0x30, 0x57, 0x06, 0x09])),
        (
            "k-old.txt",
            pem(
                "RSA PRIVATE KEY",
                &format!("Proc-Type: 4,ENCRYPTED\nDEK-Info: AES-128-CBC,0A\n\n{}", lines(&shaped(b"", 1200, 11), 64)),
            ),
        ),
        ("k-sshecdsa.txt", pem("OPENSSH PRIVATE KEY", &lines(&shaped(OPENSSH, 250, 12), 70))),
        ("k-sshrsa.txt", pem("OPENSSH PRIVATE KEY", &lines(&shaped(OPENSSH, 1800, 13), 70))),
        (
            "k-sshsealed.txt",
            pem("OPENSSH PRIVATE KEY", &lines(&shaped(b"openssh-key-v1\0\0\0\0\naes256-ctr", 400, 14), 70)),
        ),
        ("pgp.txt", pgp(&[0x94, 0x58, 0x04])),
        ("k-pgprsa2048.txt", pgp(&[0x95, 0x03, 0x98, 0x04])),
        ("k-pgpnistp256.txt", pgp(&[0x94, 0x77, 0x04])),
        ("ssh2.txt", ssh2(&[0x3f, 0x6f, 0xf9, 0xeb])),
        ("openssh in ssh2", ssh2(OPENSSH)),
        ("putty.txt", putty(96)),
        ("puttydsa.txt", putty(24)),
        ("agekey.txt", format!("# created: 2026-12-26\n# public key: age1none\n{}\n", age())),
        ("age, against quantum computers", age().replace("KEY-1", "KEY-PQ-1")),
        ("r-nebula.txt", raw("NEBULA ED25519 PRIVATE KEY", 64, 15)),
        ("r-nebulax.txt", raw("NEBULA X25519 PRIVATE KEY", 32, 16)),
        ("r-cosign.txt", pem("ENCRYPTED SIGSTORE PRIVATE KEY", &cosign.join("\n"))),
    ]
}
