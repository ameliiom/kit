//! A mod's data kept as one text file in the world's folder, loaded when the first player's file
//! is read and saved with the world: `WorldFile::new("share-chests.txt")` in a static, then
//! `world` from `player_load_from_file`, `save` from `world_saved`, `stop` from `server_stopping`.
//! A file that doesn't read starts empty and the old one is kept aside as `.broken`.
use super::sync::lock;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// What a world file holds: written and read back as text, saved only when changed.
pub trait WorldText: Default {
    fn from_text(text: &str) -> Option<Self>;
    fn to_text(&self) -> String;
    /// Changed since the last save.
    fn dirty(&self) -> bool;
    fn saved(&mut self);
}

pub struct WorldFile<T> {
    name: &'static str,
    open: Mutex<Option<(PathBuf, T)>>,
}

impl<T: WorldText> WorldFile<T> {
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
        let Ok(text) = std::fs::read_to_string(&path) else { return T::default() };
        T::from_text(&text).unwrap_or_else(|| {
            eprintln!("[kit] {} doesn't read; kept aside as .broken", path.display());
            let _ = std::fs::rename(&path, path.with_extension("broken"));
            T::default()
        })
    }

    fn write(&self, world: &Path, data: &mut T) {
        if !data.dirty() {
            return;
        }
        let path = world.join(self.name);
        let tmp = path.with_extension("tmp");
        match std::fs::write(&tmp, data.to_text()).and_then(|()| std::fs::rename(&tmp, &path)) {
            Ok(()) => data.saved(),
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
