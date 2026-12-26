"""The real clients of `cut`, and every way they change a folder."""

import os
import struct
import subprocess

# A folder that is there, and one that is gone: `cat` tells neither.
DIR, NO_DIR = object(), object()


class Clients:
    def __init__(self, work, server):
        self.work, self.server = work, server

    def options(self, who):
        said = ["IdentitiesOnly=yes", "StrictHostKeyChecking=no", "UserKnownHostsFile=/dev/null", "LogLevel=ERROR",
                f"Port={self.server.ssh}", "SetEnv=NO_COLOR=1"]
        words = ["-F", "none", "-i", f"{self.work}/{who}"]
        for option in said:
            words += ["-o", option]
        return words

    def ssh(self, who, *words, data=b""):
        return subprocess.run(["ssh", *self.options(who), "127.0.0.1", *words], input=data, capture_output=True, timeout=60)

    def program(self, *words, **kw):
        done = subprocess.run(words, capture_output=True, timeout=120, **kw)
        if done.returncode:
            raise SystemExit(f"{words[0]} failed: {done.stderr.decode(errors='replace')}")


class Sftp:
    """As much of the protocol as tells the moment each change is said to be done, which no client of the system does."""

    def __init__(self, clients, who):
        words = ["ssh", *clients.options(who), "-s", "127.0.0.1", "sftp"]
        self.child = subprocess.Popen(words, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
        self.send(1, struct.pack(">I", 3))
        self.receive()
        self.count = 0

    def send(self, kind, body):
        self.child.stdin.write(struct.pack(">IB", len(body) + 1, kind) + body)
        self.child.stdin.flush()

    def receive(self):
        (length,) = struct.unpack(">I", self.child.stdout.read(4))
        answer = self.child.stdout.read(length)
        return answer[0], answer[1:]

    def ask(self, kind, body):
        self.count += 1
        self.send(kind, struct.pack(">I", self.count) + body)
        answered, rest = self.receive()
        if answered == 101 and struct.unpack(">I", rest[4:8])[0] != 0:
            raise SystemExit(f"sftp refused: {rest[12:]}")
        return rest[4:]

    @staticmethod
    def text(value):
        value = value.encode() if isinstance(value, str) else value
        return struct.pack(">I", len(value)) + value

    def put(self, path, data):
        handle = self.ask(3, self.text(path) + struct.pack(">II", 2 | 8 | 16, 0))[4:]
        self.ask(6, self.text(handle) + struct.pack(">Q", 0) + self.text(data))
        self.ask(4, self.text(handle))

    def mkdir(self, path):
        self.ask(14, self.text(path) + struct.pack(">I", 0))

    def rmdir(self, path):
        self.ask(15, self.text(path))

    def remove(self, path):
        self.ask(13, self.text(path))

    def rename(self, old, new):
        self.ask(18, self.text(old) + self.text(new))

    def end(self):
        self.child.stdin.close()
        self.child.wait(timeout=60)


def post(name, turn=1):
    """A post whose page says which file and which sending of it it is."""
    return f"# {name}\n\nThe words of {name}, sending {turn}: zq{name.replace('/', 'x').replace('-', 'x')}{turn}zq.\n".encode()


def changes(clients, told):
    """Changes the folder in every way, and calls `told` at each moment a client hears that a change is done."""
    work, who = clients.work, "wren"

    def sent(path, turn=1):
        return {path: post(path.removesuffix(".md"), turn)}

    done = clients.ssh(who, "pipe.md", data=post("pipe"))
    if done.returncode:
        raise SystemExit(f"the pipe failed: {done.stderr.decode()} {clients.server.said()[-1500:]}")
    told("a pipe", sent("pipe.md"))

    sftp = Sftp(clients, who)
    sftp.put("put.md", post("put"))
    told("sftp put", sent("put.md"))
    sftp.put("put.md", post("put", 2))
    told("sftp put over a file", sent("put.md", 2))
    sftp.mkdir("notes")
    told("sftp mkdir", {"notes": DIR})
    sftp.put("notes/in.md", post("notes/in"))
    told("sftp put in a folder", sent("notes/in.md"))
    sftp.rename("notes/in.md", "notes/moved.md")
    told("sftp rename", {"notes/in.md": None, "notes/moved.md": post("notes/in")})
    sftp.put("gone.md", post("gone"))
    told("sftp put", sent("gone.md"))
    sftp.remove("gone.md")
    told("sftp remove", {"gone.md": None})
    sftp.mkdir("empty")
    told("sftp mkdir", {"empty": DIR})
    sftp.rmdir("empty")
    told("sftp rmdir", {"empty": NO_DIR})
    sftp.end()

    sink = subprocess.Popen(
        ["ssh", *clients.options(who), "127.0.0.1", "scp", "-t", "/"],
        stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
    )

    def heard():
        assert sink.stdout.read(1) == b"\0", "scp refused"

    heard()
    for name in ["old-one", "old-two"]:
        data = post(name)
        sink.stdin.write(f"C0644 {len(data)} {name}.md\n".encode())
        sink.stdin.flush()
        heard()
        sink.stdin.write(data + b"\0")
        sink.stdin.flush()
        heard()
        told("scp -O", sent(f"{name}.md"))
    sink.stdin.close()
    sink.wait(timeout=60)

    for folder, names in [("one", ["scp-a", "scp-b"]), ("two", [f"synced-{n}" for n in range(24)])]:
        os.makedirs(f"{work}/{folder}")
        for name in names:
            with open(f"{work}/{folder}/{name}.md", "wb") as file:
                file.write(post(name))
    clients.program("scp", *clients.options(who), f"{work}/one/scp-a.md", f"{work}/one/scp-b.md", "127.0.0.1:/")
    told("scp", sent("scp-a.md") | sent("scp-b.md"))
    ssh = " ".join(["ssh", *clients.options(who)])
    clients.program("rsync", "-r", "-e", ssh, f"{work}/two/", "127.0.0.1:/")
    told("rsync", {f"synced-{n}.md": post(f"synced-{n}") for n in range(24)})

    assert clients.ssh(who, "mv", "synced-0.md", "renamed.md").returncode == 0
    told("mv", {"synced-0.md": None, "renamed.md": post("synced-0")})
    assert clients.ssh(who, "rm", "synced-1.md").returncode == 0
    told("rm", {"synced-1.md": None})

    repo = f"{work}/repo"
    os.makedirs(repo)
    with open(f"{repo}/pushed.md", "wb") as file:
        file.write(post("pushed"))
    env = dict(os.environ, GIT_SSH_COMMAND=ssh, GIT_SSH_VARIANT="ssh", GIT_CONFIG_GLOBAL="/dev/null")
    git = ["git", "-C", repo, "-c", "user.name=wren", "-c", "user.email=wren@localhost"]
    for words in [["init", "-q", "-b", "main"], ["add", "-A"], ["commit", "-q", "-m", "a"]]:
        clients.program(*git, *words, env=env)
    clients.program(*git, "push", "-q", f"ssh://127.0.0.1:{clients.server.ssh}/", "main", env=env)
    told("git push", sent("pushed.md"))
