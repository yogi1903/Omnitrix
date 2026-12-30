use omni_session::Session;
use std::{
    fs::{self, File},
    io,
    path::{Path, PathBuf},
};

pub struct Store {
    root: PathBuf,
    _lock: File,
}

impl Store {
    pub fn open() -> io::Result<Self> {
        let root = std::env::var_os("OMNI_DATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                PathBuf::from(std::env::var_os("LOCALAPPDATA").expect("Windows user folder"))
                    .join("Omnitrix")
            });
        Self::at(&root)
    }
    fn at(root: &Path) -> io::Result<Self> {
        let root = root.join("chats");
        fs::create_dir_all(&root)?;
        let lock = File::options()
            .write(true)
            .create(true)
            .truncate(false)
            .open(root.join("instance.lock"))?;
        lock.try_lock()?;
        Ok(Self { root, _lock: lock })
    }
    pub fn has_agenda(&self) -> bool {
        self.root
            .parent()
            .is_some_and(|p| p.join("assistant.sqlite3").is_file())
    }

    pub fn load(&self) -> io::Result<Vec<(String, Session)>> {
        let mut result = Vec::new();
        for index in 0.. {
            let path = self.root.join(format!("{index}.json"));
            if !path.try_exists()? {
                break;
            }
            let entry: (String, Session) = serde_json::from_reader(File::open(path)?)?;
            if entry.1.scope() != omni_session::Scope::Private
                || !entry.1.messages().len().is_multiple_of(2)
            {
                return Err(io::Error::other("Invalid private conversation"));
            }
            result.push(entry);
        }
        Ok(result)
    }
    pub fn save(&self, index: usize, title: &str, session: &Session) -> io::Result<()> {
        let mut temp = tempfile::NamedTempFile::new_in(&self.root)?;
        serde_json::to_writer(&mut temp, &(title, session))?;
        temp.as_file().sync_all()?;
        temp.persist(self.root.join(format!("{index}.json")))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lock_restore_and_clear() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::at(dir.path()).unwrap();
        assert!(Store::at(dir.path()).is_err());
        let mut chat = Session::default();
        chat.submit("hello");
        store.save(0, "Chat", &chat).unwrap();
        assert!(store.load().unwrap()[0].1.context().is_empty());
        chat.reply("🌏", true);
        store.save(0, "Chat", &chat).unwrap();
        drop(store);
        let store = Store::at(dir.path()).unwrap();
        assert_eq!(store.load().unwrap()[0].1.messages(), chat.messages());
        chat.clear();
        store.save(0, "Chat", &chat).unwrap();
        assert!(store.load().unwrap()[0].1.messages().is_empty());
    }
}
