use super::Gate;

#[test]
fn a_server_is_a_host_and_maybe_a_port_and_no_forge() {
    for text in ["uses.ink", "localhost:2301", "[::1]:2222", "10.0.0.2"] {
        assert!(text.parse::<Gate>().is_ok(), "{text}");
    }
    for text in ["", "https://uses.ink", "me@uses.ink", "uses.ink/", "uses.ink:x", "a b"] {
        assert!(text.parse::<Gate>().is_err(), "{text}");
    }
    for text in ["-n", "--delete", "*", "~", "a;b", "a'b", "x.y:0", "1", "a_b", ".", "a$(x)"] {
        assert!(text.parse::<Gate>().is_err(), "{text}");
    }
    for (written, printed) in [("us\u{435}s.ink", "xn--uss-sdd.ink"), ("us\u{200b}es.ink", "uses.ink")] {
        assert_eq!(written.parse::<Gate>().unwrap().to_string(), printed);
    }
    assert_eq!(Gate::of_remote("uses.ink:/"), "uses.ink".parse().ok());
    assert_eq!(Gate::of_remote("ssh://localhost:2301/"), "localhost:2301".parse().ok());
    for url in ["git@github.com:wren/blog.git", "git@github.com:/", "https://uses.ink/", "uses.ink:blog", "/srv/x"] {
        assert_eq!(Gate::of_remote(url), None, "{url}");
    }
}

#[test]
fn a_command_names_the_port_only_when_it_must() {
    let domain = "https://uses.ink".parse().unwrap();
    let usual = Gate::new(&domain, 22);
    assert_eq!(usual.ssh(&[]), "ssh uses.ink");
    assert_eq!(usual.join(), "ssh join@uses.ink");
    assert_eq!(usual.forget(), "ssh-keygen -R uses.ink");
    assert_eq!(Gate::new(&domain, 2222).forget(), "ssh-keygen -R '[uses.ink]:2222'");
    assert_eq!(usual.rsync("./blog/"), "rsync -r ./blog/ uses.ink:/");
    assert_eq!(usual.mirror("./blog/"), "rsync -r --delete ./blog/ uses.ink:/");
    assert_eq!(usual.scp("post.md"), "scp post.md uses.ink:/");
    assert_eq!(usual.whole("./blog/"), "scp -r ./blog/. uses.ink:/");
    assert_eq!(usual.fetch("./copy"), "scp -r uses.ink:/ ./copy");
    assert_eq!(usual.every("md"), "scp *.md uses.ink:/");
    assert_eq!(usual.sftp(), "sftp uses.ink");
    assert_eq!(usual.remote(), "uses.ink:/");
    assert_eq!(usual.pipe("# hi", "hi.md"), "echo '# hi' | ssh uses.ink hi.md");
    assert_eq!(usual.push(), "git push uses.ink:/ main");
    let other = Gate::new(&domain, 2222);
    assert_eq!(other.ssh(&["rm", "my notes.md"]), "ssh -p 2222 uses.ink rm 'my notes.md'");
    assert_eq!(other.join(), "ssh -p 2222 join@uses.ink");
    let once = other.once("ink-job", "7k2mp-9xqdr");
    assert_eq!(once, "ssh -p 2222 -i ink-job -o 'IdentitiesOnly=yes' 7k2mp-9xqdr@uses.ink status");
    assert_eq!(other.rsync("./blog/"), "rsync -e 'ssh -p 2222' -r ./blog/ uses.ink:/");
    assert_eq!(other.scp("post.md"), "scp -P 2222 post.md uses.ink:/");
    assert_eq!(other.fetch("./copy"), "scp -P 2222 -r uses.ink:/ ./copy");
    assert_eq!(other.every("md"), "scp -P 2222 *.md uses.ink:/");
    assert_eq!(other.sftp(), "sftp -P 2222 uses.ink");
    assert_eq!(other.remote(), "ssh://uses.ink:2222/");
}

/// Tried against ssh and ssh-keygen: neither finds an address of IPv6 in brackets, unless a port follows them.
#[test]
fn an_address_of_ipv6_is_named_as_ssh_knows_it() {
    let (usual, other): (Gate, Gate) = ("[::1]".parse().unwrap(), "[::1]:2222".parse().unwrap());
    assert_eq!(usual.forget(), "ssh-keygen -R ::1");
    assert_eq!(other.forget(), "ssh-keygen -R '[::1]:2222'");
    assert_eq!(usual.ssh(&[]), "ssh ::1");
    assert_eq!(other.join(), "ssh -p 2222 join@::1");
    assert_eq!(other.host(), "::1");
    // Where a path follows, the brackets keep its colon apart.
    assert_eq!(usual.remote(), "[::1]:/");
}
