//! GitHub pictures for comment authors: `@login` for someone else, the `gh` user for the
//! reviewer's own. Fetched and cached on disk off the UI thread, decoded by Rune's image cache;
//! a card asks with a map lookup and shows the initial until a picture lands.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use rune::{Image, ImageCache, Waker};

const FRESH: Duration = Duration::from_secs(7 * 24 * 60 * 60);
const PX: u32 = 64;

enum Got {
    Me(Option<String>),
    Picture(String, Option<Vec<u8>>),
}

enum Slot {
    Asked,
    Ready(Image),
    Missing,
}

pub struct Avatars {
    on: bool,
    dir: PathBuf,
    me: Option<String>,
    cache: Option<ImageCache>,
    slots: RefCell<HashMap<String, Slot>>,
    tx: Sender<Got>,
    rx: Receiver<Got>,
    wake: Option<Waker>,
}

impl Default for Avatars {
    fn default() -> Self {
        let (tx, rx) = channel();
        Avatars {
            on: false,
            dir: rain_comments::store::data_dir().join("avatars"),
            me: None,
            cache: None,
            slots: RefCell::default(),
            tx,
            rx,
            wake: None,
        }
    }
}

/// The GitHub login behind a comment author: someone else's `@login`, or the reviewer's own
/// (`None` or empty) as `me`. Agents and other names have none.
pub fn login_of<'a>(author: Option<&'a str>, me: Option<&'a str>) -> Option<&'a str> {
    let login = match author.map(str::trim) {
        None | Some("") => me?,
        Some(a) => a.strip_prefix('@')?,
    };
    let login = login.strip_suffix("[bot]").unwrap_or(login);
    (!login.is_empty() && login.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')).then_some(login)
}

fn fresh(path: &Path) -> Option<bool> {
    let age = std::fs::metadata(path).ok()?.modified().ok()?.elapsed().ok()?;
    Some(age < FRESH)
}

impl Avatars {
    /// Turns fetching on, waking the window through `waker` as answers and pictures land.
    pub fn start(&mut self, waker: Waker) {
        if self.on {
            return;
        }
        self.on = true;
        self.cache = Some(ImageCache::new(waker.clone()));
        self.wake = Some(waker.clone());
        let (tx, dir) = (self.tx.clone(), self.dir.clone());
        let _ = std::thread::Builder::new().name("rain-gh-login".into()).spawn(move || {
            let _ = tx.send(Got::Me(my_login(&dir)));
            waker();
        });
    }

    /// Takes in what the fetches found; whether anything did.
    pub fn poll(&mut self) -> bool {
        let mut changed = false;
        for got in self.rx.try_iter() {
            changed = true;
            match got {
                Got::Me(login) => self.me = login,
                Got::Picture(login, bytes) => {
                    let slot = match (bytes, &self.cache) {
                        (Some(b), Some(cache)) => Slot::Ready(cache.load(b)),
                        _ => Slot::Missing,
                    };
                    self.slots.get_mut().insert(login, slot);
                }
            }
        }
        changed
    }

    /// `author`'s picture once it is here; the first ask starts its fetch.
    pub fn picture(&self, author: Option<&str>) -> Option<Image> {
        if !self.on {
            return None;
        }
        let login = login_of(author, self.me.as_deref())?;
        let mut slots = self.slots.borrow_mut();
        match slots.get(login) {
            Some(Slot::Ready(image)) => Some(image.clone()),
            Some(Slot::Asked | Slot::Missing) => None,
            None => {
                slots.insert(login.to_owned(), Slot::Asked);
                self.fetch(login.to_owned());
                None
            }
        }
    }

    #[cfg(test)]
    pub(crate) fn ready_for_test(&mut self, me: &str, logins: &[&str]) {
        const PNG: &[u8] = &[
            0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 0x0d, 0x49, 0x48, 0x44, 0x52, 0, 0, 0, 1, 0, 0, 0, 1, 8, 6, 0, 0, 0,
            0x1f, 0x15, 0xc4, 0x89, 0, 0, 0, 0x0d, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0xf8, 0xcf, 0xc0, 0xf0, 0x1f, 0, 5, 0, 1,
            0xff, 0x89, 0x99, 0x3d, 0x1d, 0, 0, 0, 0, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
        ];
        self.on = true;
        self.me = Some(me.to_owned());
        let cache = self.cache.get_or_insert_with(|| ImageCache::new(std::sync::Arc::new(|| {})));
        let image = cache.load(PNG);
        image.wait().expect("decode the test avatar before measuring frames");
        for login in logins {
            self.slots.get_mut().insert((*login).to_owned(), Slot::Ready(image.clone()));
        }
    }

    fn fetch(&self, login: String) {
        let (tx, dir, wake) = (self.tx.clone(), self.dir.clone(), self.wake.clone());
        let _ = std::thread::Builder::new().name("rain-avatar".into()).spawn(move || {
            let bytes = picture_bytes(&dir, &login);
            let _ = tx.send(Got::Picture(login, bytes));
            if let Some(w) = wake {
                w();
            }
        });
    }
}

/// The cached login when fresh, else `gh`'s, cached for next time; the stale one offline.
fn my_login(dir: &Path) -> Option<String> {
    let file = dir.join("me");
    let cached = || {
        std::fs::read_to_string(&file)
            .ok()
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty())
    };
    if fresh(&file) == Some(true) {
        return cached();
    }
    let out = std::process::Command::new("gh")
        .args(["api", "user", "--jq", ".login"])
        .output()
        .ok();
    let login = out
        .filter(|o| o.status.success())
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty());
    match login {
        Some(l) => {
            let _ = std::fs::create_dir_all(dir).and_then(|()| std::fs::write(&file, &l));
            Some(l)
        }
        None => cached(),
    }
}

/// The cached picture when fresh, else GitHub's, cached; the stale one when GitHub can't answer.
fn picture_bytes(dir: &Path, login: &str) -> Option<Vec<u8>> {
    let file = dir.join(format!("{login}.png"));
    if fresh(&file) == Some(true) {
        return std::fs::read(&file).ok();
    }
    match download(login) {
        Some(bytes) => {
            let _ = std::fs::create_dir_all(dir).and_then(|()| std::fs::write(&file, &bytes));
            Some(bytes)
        }
        None => std::fs::read(&file).ok(),
    }
}

fn download(login: &str) -> Option<Vec<u8>> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(10)))
        .build()
        .into();
    let mut res = agent.get(format!("https://github.com/{login}.png?size={PX}")).call().ok()?;
    let bytes = res.body_mut().read_to_vec().ok()?;
    (!bytes.is_empty()).then_some(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authors_map_to_logins_and_agents_have_none() {
        assert_eq!(login_of(Some("@octocat"), Some("me")), Some("octocat"));
        assert_eq!(login_of(None, Some("me")), Some("me"), "the reviewer's own");
        assert_eq!(login_of(Some("  "), Some("me")), Some("me"));
        assert_eq!(login_of(None, None), None, "no gh login, no picture");
        assert_eq!(login_of(Some("claude"), Some("me")), None, "an agent keeps its initial");
        assert_eq!(login_of(Some("@dependabot[bot]"), None), Some("dependabot"));
        assert_eq!(login_of(Some("@../etc"), None), None, "only a login goes in a URL or a path");
    }

    #[test]
    fn off_it_never_fetches_and_shows_no_picture() {
        let a = Avatars::default();
        assert!(a.picture(Some("@octocat")).is_none());
        assert!(a.slots.borrow().is_empty(), "nothing asked while off");
    }

    #[test]
    #[ignore = "reaches github.com"]
    fn a_real_picture_downloads_and_caches() {
        let dir = std::env::temp_dir().join(format!("rain-avatars-{}", std::process::id()));
        let bytes = picture_bytes(&dir, "octocat").expect("a picture");
        assert_eq!(&bytes[..4], b"\x89PNG", "a PNG");
        assert!(dir.join("octocat.png").exists(), "cached for next time");
        let _ = std::fs::remove_dir_all(dir);
    }
}
