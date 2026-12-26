//! Files that hold a private key.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;

use super::kinds::{self, ed25519, openssh, putty, rsa, rsa_body};
use super::{Files, fenced, lines, pem, shaped};

fn utf16(text: &str, mark: bool, order: fn(u16) -> [u8; 2]) -> Vec<u8> {
    mark.then_some(0xfeff).into_iter().chain(text.encode_utf16()).flat_map(order).collect()
}

/// Each line of a text as `write` puts it.
fn every(text: &str, write: impl Fn(&str) -> String) -> String {
    text.lines().map(write).collect()
}

/// The body of an armoured key wrapped anew.
fn wrapped(key: &str, wide: usize) -> String {
    let body: Vec<char> = key.lines().filter(|line| !line.starts_with('-')).flat_map(str::chars).collect();
    let body: Vec<String> = body.chunks(wide).map(|line| line.iter().collect()).collect();
    let (first, last) = (key.lines().next().unwrap_or_default(), key.lines().next_back().unwrap_or_default());
    format!("{first}\n{}\n{last}\n", body.join("\n"))
}

fn json(key: &str) -> String {
    key.replace('\n', "\\n")
}

pub fn files() -> Files {
    let mut all: Files = kinds::all().into_iter().map(|(name, text)| (name, text.into_bytes())).collect();
    let texts = written().into_iter().chain(mixed()).chain(unended());
    all.extend(texts.map(|(name, text)| (name, text.into_bytes())));
    all.extend(encoded());
    all
}

/// Where a key stands, and what ends its lines.
fn written() -> Vec<(&'static str, String)> {
    let key = rsa();
    let cert = pem("CERTIFICATE", &rsa_body());
    let more = |times: usize, end: &str| format!("more of it{end}").repeat(times);
    let edge = |edge: &str| key.lines().flat_map(|line| [edge, line, "\n"]).collect::<String>();
    let sshkey = openssh();
    vec![
        ("certkey.txt", format!("{cert}{key}")),
        ("keycert.txt", format!("{key}{cert}")),
        ("ecparam.txt", pem("EC PARAMETERS", "BggqhkjOPQMBBw==") + &pem("EC PRIVATE KEY", &rsa_body())),
        ("trailing.txt", format!("{key}# for the server\n")),
        ("bom.txt", format!("\u{feff}{key}")),
        ("indented.txt", edge("    ")),
        ("quoted.md", edge("> ")),
        ("inpost.md", format!("# notes\n\nmine:\n\n{}\nand more.\n", fenced(&sshkey, |line| format!("{line}\n")))),
        ("front.md", format!("---\nsummary: |\n{}---\nhello\n", edge("  "))),
        ("fronttoml.md", format!("+++\nsummary = '''\n{sshkey}'''\n+++\nhello\n")),
        ("comment.md", format!("hello\n\n<!--\n{sshkey}-->\n")),
        ("crlf.txt", key.replace('\n', "\r\n")),
        ("cr.md", key.replace('\n', "\r")),
        ("doubled", key.replace('\n', "\n\n")),
        ("two returns and a feed", key.replace('\n', "\r\r\n")),
        ("late.txt", more(20_000, "\n") + &key),
        ("latepost.md", more(6000, "\n\n") + &key),
        ("longline.txt", "x".repeat(300_000) + &key),
        ("oneline.txt", key.replace('\n', "")),
        ("spaces.txt", key.replace('\n', " ")),
        ("json.txt", format!("{{\"private_key\": \"{}\"}}", json(&key))),
        ("table.md", format!("| key |\n|---|\n{}", every(&key, |line| format!("| {line} |\n")))),
        ("a comment of dashes", pem("PRIVATE KEY", &format!("Comment: mine ---- not yours\n{}", rsa_body()))),
        (
            "a long comment",
            pem("PRIVATE KEY", &format!("Comment: {}\n\n{}", "long words here ".repeat(160), rsa_body())),
        ),
        ("comment.svg", format!("<svg xmlns=\"http://www.w3.org/2000/svg\"><!-- {key} --></svg>")),
        ("text.png", format!("\u{89}PNG\r\n\u{1a}\n\0\0\u{6}\u{a0}tEXtComment\0{key}\0\0\0\0IEND")),
        ("narrow.txt", wrapped(&key, 36)),
        ("r-ed48.txt", wrapped(&ed25519(), 48)),
        ("r-ed44.txt", wrapped(&ed25519(), 44)),
        ("r-ed41.txt", wrapped(&ed25519(), 41)),
    ]
}

/// With something stuck to its lines, or written inside other text.
fn mixed() -> Vec<(&'static str, String)> {
    let key = rsa();
    let each = |write: &dyn Fn(&str) -> String| fenced(&key, write);
    let ppk = putty(96);
    let cut = |key: &str, at: usize| {
        let (one, two): (Vec<&str>, Vec<&str>) = (key.lines().take(at).collect(), key.lines().skip(at).collect());
        format!("```\n{}\n```\n\nand the rest of it goes on here:\n\n```\n{}\n```\n", one.join("\n"), two.join("\n"))
    };
    let wg = STANDARD.encode(shaped(&[0x90, 0x11], 32, 17));
    vec![
        ("python.md", each(&|line| format!("    b\"{line}\\n\"\n"))),
        ("plainpy.md", each(&|line| format!("    \"{line}\\n\"\n"))),
        ("edpybytes.md", fenced(&ed25519(), |line| format!("    b\"{line}\\n\"\n"))),
        ("java.md", each(&|line| format!("    \"{line}\\n\" +\n"))),
        ("grep.txt", each(&|line| format!("id_rsa:{line}\n"))),
        ("grepn.md", each(&|line| format!("12:{line}\n"))),
        ("catn.md", each(&|line| format!("   12\t{line}\n"))),
        ("diff.md", each(&|line| format!("-{line}\n"))),
        ("added.md", each(&|line| format!("+{line}\n"))),
        ("envlines.md", each(&|line| format!("key={line}\n"))),
        ("echo.md", each(&|line| format!("echo {line}>>key.pem\n"))),
        ("env.md", format!("```\nKEY=\"{}\"\n```\n", json(&key))),
        ("m-env.txt", format!("PORT=1\nKEY=\"{}\"\nX=2\n", json(&key))),
        ("m-envssh.txt", format!("KEY='{}'\n", json(&openssh()))),
        ("m-json.md", format!("```json\n{{\n  \"private_key\": \"{}\"\n}}\n```\n", json(&ed25519()))),
        ("m-yaml.md", format!("data:\n  key: |\n{}", every(&openssh(), |line| format!("    {line}\n")))),
        ("m-cut.md", cut(&key, 9)),
        ("m-cutssh.md", cut(&openssh(), 2)),
        ("breaks.md", key.replace('\n', "<br>")),
        ("entity.txt", format!("<key value=\"{}\"/>\n", key.replace('\n', "&#10;"))),
        ("lines.svg", each(&|line| format!("<tspan x=\"0\" dy=\"9\">{line}</tspan>"))),
        ("pre.md", format!("<pre>{key}</pre>\n")),
        ("hard.md", key.replace('\n', "\\\n")),
        ("escaped.md", key.replace("-----", "\\-\\-\\-\\-\\-")),
        ("dashes.md", key.replace("-----", "\u{2014}\u{2013}")),
        ("r-emdash.md", key.replace("-----", "\u{2014}\u{2014}-")),
        ("r-u000a.txt", key.replace('\n', "\\u000a")),
        ("percent.txt", key.replace('+', "%2B").replace('/', "%2F").replace('\n', "%0A").replace(' ', "%20")),
        ("puttycr.txt", ppk.replace('\n', "\r")),
        ("puttycrlf", ppk.replace('\n', "\r\n")),
        ("puttyjson.txt", format!("{{\"ppk\": \"{}\"}}", ppk.replace('\n', "\\r\\n"))),
        ("r-pputtyquote.md", every(&ppk, |line| format!("> {line}\n"))),
        ("r-puttypy.md", every(&ppk, |line| format!("    \"{line}\\n\"\n"))),
        ("r-puttytable.md", every(&ppk, |line| format!("| {line} |\n"))),
        ("putty, numbered", every(&ppk, |line| format!("6 | {line}\n"))),
        ("putty, quoted in json", format!("{{\"ppk\": \"{}\"}}", every(&ppk, |line| format!("> {line}\\n")))),
        ("wg.md", format!("```\n[Interface]\nPrivateKey = {wg}\n```\n")),
        ("m-wgq.md", format!("> [Interface]\n> PrivateKey={wg}\n> Address = 10.0.0.1/24\n")),
    ]
}

/// Without its last line, or with something stuck: it then has to begin as its kind does, and its last line may be short.
fn unended() -> Vec<(&'static str, String)> {
    let ed448 =
        kinds::all().into_iter().find(|(name, _)| *name == "k-ed448.txt").map(|(_, key)| key).unwrap_or_default();
    let cut = |key: &str| every(key, |line| if line.contains("END ") { String::new() } else { format!("{line}\n") });
    vec![
        ("no last line", cut(&rsa())),
        ("no last line, ed448", cut(&ed448)),
        ("ed448 in python", fenced(&ed448, |line| format!("    b\"{line}\\n\"\n"))),
    ]
}

/// A whole PEM in base64, and the same text in two bytes a letter.
fn encoded() -> Files {
    let coded = STANDARD.encode(pem("RSA PRIVATE KEY", &rsa_body()));
    let certificate =
        STANDARD.encode(pem("CERTIFICATE", &lines(&shaped(&[0x30, 0x82, 0x03, 0x10, 0x30], 790, 18), 64)));
    let folded: Vec<&str> = coded.as_bytes().chunks(76).filter_map(|line| std::str::from_utf8(line).ok()).collect();
    let key = rsa();
    let texts = [
        ("kube.txt", format!("users:\n- user:\n    client-key-data: {coded}\n")),
        (
            "m-kube.md",
            format!("```yaml\n    client-certificate-data: {certificate}\n    client-key-data: {coded}\n```\n"),
        ),
        ("m-kubejson.txt", format!("{{\"user\":{{\"client-key-data\":\"{coded}\"}}}}")),
        ("m-kubeblock.txt", format!("client-key-data: |\n  {}\n", folded.join("\n  "))),
        ("m-secret.txt", format!("kind: Secret\ntype: kubernetes.io/tls\ndata:\n  tls.key: {coded}\n")),
        ("m-b64.txt", format!("{coded}\n")),
        ("wrapped by base64", folded.join("\n") + "\n"),
    ];
    let mut all: Files = texts.into_iter().map(|(name, text)| (name, text.into_bytes())).collect();
    all.extend([
        ("utf16.txt", utf16(&key, true, u16::to_le_bytes)),
        ("utf16be.txt", utf16(&key, true, u16::to_be_bytes)),
        ("utf16nobom.txt", utf16(&key, false, u16::to_le_bytes)),
    ]);
    all
}
