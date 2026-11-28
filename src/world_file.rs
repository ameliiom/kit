//! A mod's data kept as one text file in the world's folder, loaded when the first player's file
//! is read and saved with the world: `WorldFile::new("share-chests.txt")` in a static, then
//! `world` from `player_load_from_file`, `save` from `world_saved`, `stop` from `server_stopping`.
//! A file that doesn't read starts empty and the old one is kept aside as `.broken`.
//!
//! The file holds bytes ([`WorldData`]); data kept as text implements [`WorldText`] and is a
//! `WorldData` through it.
use super::sync::lock;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// What a world file holds: written and read back as bytes, saved only when changed.
pub trait WorldData: Default {
    fn from_bytes(bytes: &[u8]) -> Option<Self>;
    fn to_bytes(&self) -> Vec<u8>;
    /// Changed since the last save.
    fn dirty(&self) -> bool;
    fn saved(&mut self);
}

/// World data kept as text (UTF-8).
pub trait WorldText: Default {
    fn from_text(text: &str) -> Option<Self>;
    fn to_text(&self) -> String;
    /// Changed since the last save.
    fn dirty(&self) -> bool;
    fn saved(&mut self);
}

impl<T: WorldText> WorldData for T {
    fn from_bytes(bytes: &[u8]) -> Option<Self> {
        T::from_text(std::str::from_utf8(bytes).ok()?)
    }
    fn to_bytes(&self) -> Vec<u8> {
        self.to_text().into_bytes()
    }
    fn dirty(&self) -> bool {
        WorldText::dirty(self)
    }
    fn saved(&mut self) {
        WorldText::saved(self)
    }
}

pub struct WorldFile<T> {
    name: &'static str,
    open: Mutex<Option<(PathBuf, T)>>,
}

impl<T: WorldData> WorldFile<T> {
    pub const fn new(name: &'static str) -> Self {
        Self { name, open: Mutex::new(None) }
    }

    /// A player's file was read from `<world>/players/data` (`directory`): this world's file
    /// loads, once per world (another world's is saved first).
    pub fn world(&self, directory: &Path) {
        let Some(world) = directory.parent().and_then(Path::parent) else { return };
        let mut open = lock(&self.open);
        if open.as_ref().is_some_and(|(w, _)| w == world) {
            return;
        }
        if let Some((w, data)) = open.as_mut() {
            self.write(w, data);
        }
        *open = Some((world.to_path_buf(), self.read(world)));
    }

    /// The open world's data, if a world is open.
    pub fn with<R>(&self, f: impl FnOnce(&mut T) -> R) -> Option<R> {
        lock(&self.open).as_mut().map(|(_, data)| f(data))
    }

    /// The world saved: so does this file, when it changed.
    pub fn save(&self) {
        if let Some((w, data)) = lock(&self.open).as_mut() {
            self.write(w, data);
        }
    }

    /// The server stops: saved, and forgotten for the next world.
    pub fn stop(&self) {
        if let Some((w, mut data)) = lock(&self.open).take() {
            self.write(&w, &mut data);
        }
    }

    fn read(&self, world: &Path) -> T {
        let path = world.join(self.name);
        let Ok(bytes) = std::fs::read(&path) else { return T::default() };
        T::from_bytes(&bytes).unwrap_or_else(|| {
            eprintln!("[kit] {} doesn't read; kept aside as .broken", path.display());
            let _ = std::fs::rename(&path, path.with_extension("broken"));
            T::default()
        })
    }

    fn write(&self, world: &Path, data: &mut T) {
        if !WorldData::dirty(data) {
            return;
        }
        let path = world.join(self.name);
        let tmp = path.with_extension("tmp");
        match std::fs::write(&tmp, data.to_bytes()).and_then(|()| std::fs::rename(&tmp, &path)) {
            Ok(()) => WorldData::saved(data),
            Err(e) => eprintln!("[kit] saving {}: {e}", path.display()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default, Debug, PartialEq)]
    struct Lines {
        lines: Vec<String>,
        dirty: bool,
    }

    impl WorldText for Lines {
        fn from_text(text: &str) -> Option<Self> {
            (!text.starts_with('!')).then(|| Lines { lines: text.lines().map(str::to_owned).collect(), dirty: false })
        }
        fn to_text(&self) -> String {
            self.lines.join("\n")
        }
        fn dirty(&self) -> bool {
            self.dirty
        }
        fn saved(&mut self) {
            self.dirty = false;
        }
    }

    #[derive(Default)]
    struct Raw {
        bytes: Vec<u8>,
        dirty: bool,
    }

    impl WorldData for Raw {
        fn from_bytes(bytes: &[u8]) -> Option<Self> {
            (bytes.first() != Some(&0xff)).then(|| Raw { bytes: bytes.to_vec(), dirty: false })
        }
        fn to_bytes(&self) -> Vec<u8> {
            self.bytes.clone()
        }
        fn dirty(&self) -> bool {
            self.dirty
        }
        fn saved(&mut self) {
            self.dirty = false;
        }
    }

    #[test]
    fn a_world_file_holds_bytes_too() {
        let world = std::env::temp_dir().join(format!("kit-world-bytes-{}", std::process::id()));
        let players = world.join("players").join("data");
        std::fs::create_dir_all(&players).unwrap();
        let file: WorldFile<Raw> = WorldFile::new("kit-test.bin");
        file.world(&players);
        file.with(|r| {
            r.bytes = vec![0, 1, 2, 250];
            r.dirty = true;
        });
        file.save();
        assert_eq!(std::fs::read(world.join("kit-test.bin")).unwrap(), [0, 1, 2, 250]);
        file.stop();
        file.world(&players);
        assert_eq!(file.with(|r| r.bytes.clone()), Some(vec![0, 1, 2, 250]));
        file.stop();
        let _ = std::fs::remove_dir_all(&world);
    }

    #[test]
    fn a_world_file_round_trips_and_keeps_a_broken_one_aside() {
        let world = std::env::temp_dir().join(format!("kit-world-file-{}", std::process::id()));
        let players = world.join("players").join("data");
        std::fs::create_dir_all(&players).unwrap();
        let file: WorldFile<Lines> = WorldFile::new("kit-test.txt");
        file.world(&players);
        file.with(|l| {
            l.lines.push("a".into());
            l.dirty = true;
        });
        file.stop();
        assert_eq!(std::fs::read_to_string(world.join("kit-test.txt")).unwrap(), "a");
        file.world(&players);
        assert_eq!(file.with(|l| l.lines.clone()), Some(vec!["a".to_owned()]));
        file.stop();
        std::fs::write(world.join("kit-test.txt"), "!bad").unwrap();
        file.world(&players);
        assert_eq!(file.with(|l| l.lines.len()), Some(0));
        assert!(world.join("kit-test.broken").exists());
        file.stop();
        let _ = std::fs::remove_dir_all(&world);
    }
}
