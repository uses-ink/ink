use std::collections::BTreeMap;
use std::path::Path;
use std::process::Output;
use std::sync::Arc;

use camino::Utf8PathBuf;
use disk::{Boot, Published};
use ink_server::{Account, Door, Github, Keys, Layout, Press, Program, Ssh, Web, Writers};
use model::Gate;
use russh::keys::PrivateKey;
use russh::keys::ssh_key::private::Ed25519Keypair;
use tokio::runtime::Runtime;
use tokio_util::sync::CancellationToken;

use crate::github::github;
use crate::host::Host;

/// A server with one account, `wren`, and the clients of this machine to talk to it.
pub struct Town {
    pub temp: tempfile::TempDir,
    pub layout: Layout,
    keys: Keys,
    pub writers: Writers,
    pub web: Arc<Web>,
    pub press: Arc<Press>,
    pub port: u16,
    pub runtime: Runtime,
    /// What stops the server.
    pub stop: CancellationToken,
    /// Done once the server has stopped.
    pub served: Option<tokio::task::JoinHandle<()>>,
}

/// What a client said, and how it ended.
pub struct Done {
    pub code: i32,
    pub out: String,
    pub err: String,
}

impl Done {
    pub fn of(output: Output) -> Self {
        let text = |bytes| String::from_utf8(bytes).unwrap();
        Self { code: output.status.code().unwrap(), out: text(output.stdout), err: text(output.stderr) }
    }

    pub fn ok(&self) -> bool {
        self.code == 0
    }
}

/// Whatever a test did, all that is in a writer's folder then is of a kind that says whether it goes with them.
impl Drop for Town {
    fn drop(&mut self) {
        if std::thread::panicking() {
            return;
        }
        for (who, _) in self.writers.list().unwrap().there {
            let mut others = self.layout.others(&who).unwrap();
            others.retain(|path| !disk::whole::half(path.file_name().unwrap()));
            assert!(others.is_empty(), "`Own` in layout/writer.rs does not know {others:?}");
        }
    }
}

impl Town {
    pub fn new() -> Self {
        Self::with(|_| {})
    }

    /// A server with other limits.
    pub fn with(change: impl FnOnce(&mut Host)) -> Self {
        let temp = tempfile::tempdir().unwrap();
        let mut host = Host::new();
        change(&mut host);
        let Host { worker, room, pace, share, terms, dns, searches, lock } = host;
        let layout = Layout::new(Utf8PathBuf::from_path_buf(temp.path().join("ink")).unwrap()).waiting(lock);
        let keys = Keys::new(layout.clone());
        let domain: model::Address = "http://localhost".parse().unwrap();
        let web = Web::new(layout.clone(), domain.clone(), || jiff::Timestamp::UNIX_EPOCH, share.pace);
        let web = searches.into_iter().fold(web, Web::searching);
        let web = Arc::new(match dns {
            Some(dns) => web.fronted(Arc::new(dns.proof(layout.clone(), domain.clone()))),
            None => web,
        });
        let maker = Program { path: worker.program.clone(), hash: model::Hash::of(b"a test") };
        let press = Arc::new(Press::new(layout.clone(), domain.clone(), Arc::clone(&web), worker, room, share));
        press.identify(&maker);
        let runtime = Runtime::new().unwrap();
        let writers = Writers::new(layout.clone());
        let github = Github::new(runtime.block_on(github()));
        let door = Arc::new(Door::new(writers.clone(), Some(github), terms));
        runtime.spawn(Arc::clone(&press).wait(std::future::pending()));
        // Clients come by an address of their own, so the port the server names is any.
        let gate = Gate::new(&domain, 22);
        let ssh = Arc::new(Ssh::new(Arc::clone(&press), door, keys.clone(), gate, pace, Self::key("host")));
        let listener = runtime.block_on(tokio::net::TcpListener::bind("127.0.0.1:0")).unwrap();
        let port = listener.local_addr().unwrap().port();
        layout.claim().unwrap().bring().unwrap();
        let stop = CancellationToken::new();
        let served = Some(runtime.spawn(ssh.serve(listener, stop.clone().cancelled_owned())));
        let town = Self { temp, layout, keys, writers, web, press, port, runtime, stop, served };
        town.admit("wren", "wren");
        town
    }

    /// Gives a handle to the key of `who`.
    pub fn admit(&self, handle: &str, who: &str) {
        let key = Self::key(who).public_key().clone();
        self.writers.admit(&Account { handle: handle.parse().unwrap(), key }).unwrap();
    }

    /// The public key of `who`, as a `.pub` file has it.
    pub fn line(who: &str) -> String {
        Self::key(who).public_key().to_openssh().unwrap()
    }

    /// Takes the key of `who` off its account.
    pub fn shut_out(&self, who: &str) {
        self.keys.remove(Self::key(who).public_key()).unwrap();
    }

    pub fn key(who: &str) -> PrivateKey {
        let mut seed = [0; 32];
        seed[..who.len()].copy_from_slice(who.as_bytes());
        PrivateKey::from(Ed25519Keypair::from_seed(&seed))
    }

    /// All there is in a writer's folder, each file with what it holds.
    pub fn folder(&self, who: &str) -> BTreeMap<String, Option<Vec<u8>>> {
        Self::tree(self.layout.folder(&who.parse().unwrap()).as_std_path())
    }

    /// All there is in a folder of the client.
    pub fn local(&self, name: &str) -> BTreeMap<String, Option<Vec<u8>>> {
        Self::tree(&self.temp.path().join(name))
    }

    fn tree(root: &Path) -> BTreeMap<String, Option<Vec<u8>>> {
        let (mut tree, mut left) = (BTreeMap::new(), vec![root.to_owned()]);
        while let Some(folder) = left.pop() {
            for entry in std::fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                let name = path.strip_prefix(root).unwrap().to_str().unwrap().to_owned();
                tree.insert(name, (!path.is_dir()).then(|| std::fs::read(&path).unwrap()));
                if path.is_dir() {
                    left.push(path);
                }
            }
        }
        tree
    }

    pub fn write(&self, name: &str, text: &str) {
        let path = self.temp.path().join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    pub fn read(&self, name: &str) -> String {
        std::fs::read_to_string(self.temp.path().join(name)).unwrap()
    }

    /// The writer's site, if they have one.
    pub fn site(&self, who: &str) -> Option<Arc<Published>> {
        Published::open(&self.layout.site(&who.parse().unwrap()), Boot::now().as_ref()).unwrap()
    }

    pub fn has(&self, who: &str, route: &str) -> bool {
        self.site(who).is_some_and(|site| site.get(&route.parse().unwrap()).is_some())
    }

    /// Where its files are, as the host's commands find them.
    pub fn layout(&self) -> Layout {
        self.layout.clone()
    }

    pub fn page(&self, who: &str, route: &str) -> String {
        String::from_utf8(self.site(who).unwrap().read(&route.parse().unwrap()).unwrap()).unwrap()
    }

    /// Puts a file in a writer's folder behind the server's back, before they first come.
    pub fn put(&self, who: &str, name: &str, text: &str) {
        let folder = self.layout.folder(&who.parse().unwrap());
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join(name), text).unwrap();
    }

    /// Whether there is a file of this name in a writer's folder.
    pub fn holds(&self, who: &str, name: &str) -> bool {
        self.layout.folder(&who.parse().unwrap()).join(name).exists()
    }

    /// The names in a writer's folder.
    pub fn sent(&self, who: &str) -> Vec<String> {
        let list = std::fs::read_dir(self.layout.folder(&who.parse().unwrap())).unwrap();
        list.map(|entry| entry.unwrap().file_name().into_string().unwrap()).collect()
    }

    /// Whether a writer's site is not yet all their folder says.
    pub fn due(&self, who: &str) -> bool {
        self.layout.due(&who.parse().unwrap()).exists()
    }

    /// When a writer's next post is due, as the server keeps it.
    pub fn ahead(&self, who: &str) -> Option<String> {
        std::fs::read_to_string(self.layout.ahead(&who.parse().unwrap())).ok()
    }

    /// Where the server keeps what a writer pushed.
    pub fn repo(&self, who: &str) -> String {
        self.layout.repo(&who.parse().unwrap()).into_string()
    }

    /// Where the server keeps everything, which no writer should ever read.
    pub fn root(&self) -> &str {
        self.temp.path().to_str().unwrap()
    }
}
