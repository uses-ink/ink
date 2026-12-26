//! How the bytes of a private key begin, which tells it from all else that is written in base64.

/// How many letters are decoded to tell.
pub const HEAD: usize = 24;
/// The least letters of a line of a key: PEM has 64, and some who wrap it again 36.
pub const LINE: usize = 36;
/// The most letters that are asked for, however long the key says it is: more than any line that is the same in all keys.
pub const MOST: usize = 100;

/// How a sealed PKCS#8 key names what it is sealed with: PBES2, or one of PKCS#12. A public key names its own kind there.
const SEALED: [&[u8]; 2] = [b"\x2a\x86\x48\x86\xf7\x0d\x01\x05", b"\x2a\x86\x48\x86\xf7\x0d\x01\x0c"];

/// How many letters of base64 a key that begins so has at least; `None` when no key begins so. The packets of `OpenPGP`
/// begin as much else does, and are looked for under its label alone.
pub fn least(head: &[u8], pgp: bool) -> Option<usize> {
    // OpenSSH. Its first line holds no secret, and is the same in every key of one kind with no passphrase.
    if head.starts_with(b"openssh-key-v1\0") {
        return Some(MOST);
    }
    // ssh.com, which SSH2 armour holds, and the secret packets of OpenPGP with their version.
    let packet = matches!(
        head,
        [0x94, _, 4..=6, ..]
            | [0x95 | 0x97, _, _, 4..=6, ..]
            | [0x96, _, _, _, _, 4..=6, ..]
            | [0xc5, 0..=191, 4..=6, ..]
            | [0xc5, 192..=223, _, 4..=6, ..]
    );
    if pgp && packet || head.starts_with(&[0x3f, 0x6f, 0xf9, 0xeb]) {
        return Some(LINE * 2);
    }
    // DER: a sequence and its length, then a version, or for a sealed PKCS#8 what it is sealed with.
    let [0x30, rest @ ..] = head else { return None };
    let (many, rest) = match rest {
        [0x82, high, low, rest @ ..] => (usize::from(u16::from_be_bytes([*high, *low])), rest),
        // One byte says it all, alone or after `0x81`.
        [0x81, many, rest @ ..] | [many @ ..=0x7f, rest @ ..] => (usize::from(*many), rest),
        _ => return None,
    };
    let sealed = match rest {
        [0x30, _, 0x06, _, name @ ..] => SEALED.iter().any(|with| {
            let seen = name.len().min(with.len());
            seen >= 4 && name.starts_with(with.get(..seen).unwrap_or_default())
        }),
        _ => false,
    };
    (sealed || matches!(rest, [0x02, 0x01, 0 | 1, ..])).then_some((many * 4 / 3).min(MOST))
}
