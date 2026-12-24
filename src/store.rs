//! Projects, saved state and every file operation. No UI code.

use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File, TryLockError},
    io::{self, Write},
    path::{Path, PathBuf},
};

pub type Result<T> = std::result::Result<T, String>;

#[derive(Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: u64,
    pub name: String,
    pub folder: PathBuf,
    pub base: PathBuf,
    pub variants: Vec<PathBuf>,
    /// `None` means Original is active.
    pub active: Option<PathBuf>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
struct Data {
    next_id: u64,
    last_switched: Option<u64>,
    projects: Vec<Project>,
}

pub struct Store {
    dir: PathBuf,
    data: Data,
}

/// What the user was asked about. An answer only counts while this is still what is on disk.
#[derive(Clone, PartialEq)]
pub struct Edits {
    base: Vec<u8>,
    variant: Option<Vec<u8>>,
    /// Saving would overwrite changes made to the variant since the last switch.
    pub variant_changed: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Choice {
    Save,
    Discard,
}

pub enum Outcome {
    Done,
    Ask(Edits),
}

/// Lets only one running app use the saved setup, for as long as the returned file stays open.
pub fn lock(dir: &Path) -> Result<File> {
    create_private_dir(dir)?;
    let path = dir.join("lock");
    let file = File::create(&path).map_err(|e| failed("open", &path, e))?;
    match file.try_lock() {
        Ok(()) => Ok(file),
        Err(TryLockError::Error(e)) => Err(failed("lock", &path, e)),
        Err(TryLockError::WouldBlock) => Err(if cfg!(windows) {
            "EnvChanger is already running. Look for its icon near the clock, or behind the ^ arrow."
        } else {
            "EnvChanger is already running. Look for its icon in the menu bar."
        }
        .into()),
    }
}

impl Store {
    pub fn open(dir: PathBuf) -> Result<Self> {
        create_private_dir(&dir)?;
        let file = dir.join("projects.json");
        let data = match read_if_exists(&file)? {
            Some(bytes) => serde_json::from_slice(&bytes)
                .map_err(|e| format!("The saved setup is damaged: {} ({e})", file.display()))?,
            None => Data::default(),
        };
        Ok(Self { dir, data })
    }

    pub fn projects(&self) -> &[Project] {
        &self.data.projects
    }

    pub fn last_switched(&self) -> Option<&Project> {
        self.data.last_switched.and_then(|id| self.project(id).ok())
    }

    pub fn project(&self, id: u64) -> Result<&Project> {
        let found = self.data.projects.iter().find(|p| p.id == id);
        found.ok_or_else(|| "This project no longer exists.".into())
    }

    pub fn add(&mut self, name: &str, folder: &Path, base: &Path, variants: &[PathBuf]) -> Result<()> {
        let base = existing_file(base)?;
        if let Some(other) = self.data.projects.iter().find(|p| p.base == base) {
            return Err(format!("{} is already the base file of “{}”.", base.display(), other.name));
        }
        let mut data = self.data.clone();
        let id = data.next_id;
        data.next_id += 1;
        data.projects.push(Project {
            id,
            name: valid_name(name)?,
            folder: dunce::canonicalize(folder).map_err(|e| failed("open", folder, e))?,
            variants: valid_variants(&base, variants, &[])?,
            base,
            active: None,
        });

        let base = &data.projects[data.projects.len() - 1].base;
        let copies = self.dir.join(id.to_string());
        create_private_dir(&copies)?;
        replace(&copies.join("original"), &read(base)?)?;
        self.commit(data)
    }

    pub fn edit(&mut self, id: u64, name: &str, variants: &[PathBuf]) -> Result<()> {
        let mut data = self.data.clone();
        let project = find(&mut data, id)?;
        let variants = valid_variants(&project.base, variants, &project.variants)?;
        if let Some(active) = &project.active
            && !variants.contains(active)
        {
            return Err(format!("{} is active. Switch to another file before removing it.", active.display()));
        }
        project.name = valid_name(name)?;
        project.variants = variants;
        self.commit(data)
    }

    /// Forgets the project and deletes the app's copies. Files in the project are not touched.
    pub fn remove(&mut self, id: u64) -> Result<()> {
        let mut data = self.data.clone();
        data.projects.retain(|p| p.id != id);
        self.commit(data)?;
        let copies = self.dir.join(id.to_string());
        fs::remove_dir_all(&copies).map_err(|e| failed("delete the saved copies in", &copies, e))
    }

    /// Copies `target` (`None` for the original) over the base file. If that would lose edits,
    /// changes nothing and returns `Ask`; call again with the user's choice and those `Edits`.
    pub fn switch(&mut self, id: u64, target: Option<&Path>, answer: Option<(Choice, &Edits)>) -> Result<Outcome> {
        let old = self.data.clone();
        let project = self.project(id)?.clone();
        let original = self.dir.join(id.to_string()).join("original");
        let applied = self.dir.join(id.to_string()).join("applied");
        let old_base = read_if_exists(&project.base)?;
        let old_applied = read_if_exists(&applied)?;

        let mut bytes = match target {
            Some(variant) if !project.variants.iter().any(|v| v == variant) => {
                return Err(format!("{} is no longer part of “{}”.", variant.display(), project.name));
            }
            Some(variant) => read(variant)?,
            None if project.active.is_none() && old_base.is_some() => return Ok(Outcome::Done),
            None => read(&original)?,
        };

        match (&project.active, &old_base) {
            (Some(active), Some(base)) if old_applied.as_ref() != Some(base) => {
                let variant = read_if_exists(active)?;
                let variant_changed = variant.is_some() && variant != old_applied && variant != old_base;
                let edits = Edits { base: base.clone(), variant, variant_changed };
                match answer {
                    Some((choice, seen)) if *seen == edits => {
                        if choice == Choice::Save {
                            replace(active, base)?;
                            if target == Some(active) {
                                bytes = base.clone();
                            }
                        }
                    }
                    _ => return Ok(Outcome::Ask(edits)),
                }
            }
            (None, Some(base)) => replace(&original, base)?,
            _ => {}
        }

        let mut new = old.clone();
        new.last_switched = Some(id);
        find(&mut new, id)?.active = target.map(Into::into);

        // The app may die between any two writes. Until both are done, the state on disk must say
        // that a variant is active: then the user is asked, and the original is never overwritten.
        if target.is_some() {
            let result = replace(&applied, &bytes)
                .and_then(|()| self.commit(new))
                .and_then(|()| replace_unless_edited(&project.base, &bytes, &old_base));
            if result.is_err() {
                let _ = put_back(&applied, old_applied);
                let _ = self.commit(old);
            }
            result?;
        } else {
            replace_unless_edited(&project.base, &bytes, &old_base)?;
            if let Err(e) = self.commit(new) {
                put_back(&project.base, old_base)?;
                return Err(e);
            }
        }
        Ok(Outcome::Done)
    }

    fn commit(&mut self, data: Data) -> Result<()> {
        let json = serde_json::to_vec_pretty(&data).map_err(|e| format!("Could not save the setup: {e}"))?;
        replace(&self.dir.join("projects.json"), &json)?;
        self.data = data;
        Ok(())
    }
}

/// The file name, plus its folder when another variant has the same name.
pub fn label(project: &Project, variant: &Path) -> String {
    let name = file_name(variant);
    if project.variants.iter().filter(|v| v.file_name() == variant.file_name()).count() < 2 {
        return name;
    }
    let parent = variant.parent().unwrap_or(variant);
    match parent.strip_prefix(&project.folder) {
        Ok(p) if p.as_os_str().is_empty() => format!("{name} ({})", file_name(parent)),
        Ok(p) => format!("{name} ({})", p.display()),
        Err(_) => format!("{name} ({})", parent.display()),
    }
}

pub fn active_label(project: &Project) -> String {
    project.active.as_ref().map_or("Original".into(), |v| label(project, v))
}

pub fn file_name(path: &Path) -> String {
    path.file_name().unwrap_or(path.as_os_str()).to_string_lossy().into_owned()
}

/// Files at the top level of a folder, including dotfiles.
pub fn list_files(folder: &Path) -> Result<Vec<PathBuf>> {
    let entries = fs::read_dir(folder).map_err(|e| failed("open", folder, e))?;
    let mut files: Vec<_> = entries.flatten().map(|e| e.path()).filter(|p| p.is_file()).collect();
    files.sort();
    Ok(files)
}

fn find(data: &mut Data, id: u64) -> Result<&mut Project> {
    let found = data.projects.iter_mut().find(|p| p.id == id);
    found.ok_or_else(|| "This project no longer exists.".into())
}

fn valid_name(name: &str) -> Result<String> {
    match name.trim() {
        "" => Err("Enter a project name.".into()),
        name => Ok(name.into()),
    }
}

/// `known` variants stay valid even if their file is currently missing.
fn valid_variants(base: &Path, variants: &[PathBuf], known: &[PathBuf]) -> Result<Vec<PathBuf>> {
    let mut valid = Vec::new();
    for variant in variants {
        let path = if known.contains(variant) { variant.clone() } else { existing_file(variant)? };
        if path == base {
            return Err(format!("{} is the base file, so it cannot be a variant.", variant.display()));
        }
        if valid.contains(&path) {
            return Err(format!("{} is listed twice.", variant.display()));
        }
        valid.push(path);
    }
    if valid.is_empty() {
        return Err("Choose at least one variant file.".into());
    }
    Ok(valid)
}

/// On Windows, the folder is inside the user's local app data, which is already private.
fn create_private_dir(dir: &Path) -> Result<()> {
    let created = fs::create_dir_all(dir);
    #[cfg(unix)]
    let created = created.and_then(|()| {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(dir, fs::Permissions::from_mode(0o700))
    });
    created.map_err(|e| failed("open", dir, e))
}

fn existing_file(path: &Path) -> Result<PathBuf> {
    let path = dunce::canonicalize(path).map_err(|e| failed("open", path, e))?;
    if path.is_file() { Ok(path) } else { Err(format!("{} is not a file.", path.display())) }
}

fn failed(action: &str, path: &Path, error: io::Error) -> String {
    format!("Could not {action} {}: {error}", path.display())
}

fn read(path: &Path) -> Result<Vec<u8>> {
    fs::read(path).map_err(|e| failed("read", path, e))
}

fn read_if_exists(path: &Path) -> Result<Option<Vec<u8>>> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(failed("read", path, e)),
    }
}

fn put_back(path: &Path, bytes: Option<Vec<u8>>) -> Result<()> {
    match bytes {
        Some(bytes) => replace(path, &bytes),
        None => fs::remove_file(path).map_err(|e| failed("undo the change to", path, e)),
    }
}

/// Replaces a file in one step, so it always holds either its old or its new contents.
/// Keeps the file's permissions; new files are private to the user.
fn replace(path: &Path, bytes: &[u8]) -> Result<()> {
    write(path, bytes, None)
}

/// Like `replace`, but refuses if the file no longer holds `expected`. Writing to disk can take a
/// while, so an edit may have been saved since the file was read.
fn replace_unless_edited(path: &Path, bytes: &[u8], expected: &Option<Vec<u8>>) -> Result<()> {
    write(path, bytes, Some(expected))
}

fn write(path: &Path, bytes: &[u8], expected: Option<&Option<Vec<u8>>>) -> Result<()> {
    #[cfg(test)]
    tests::interrupt_if_requested(path);
    let write = || -> io::Result<()> {
        let path = dunce::canonicalize(path).unwrap_or_else(|_| path.into());
        let parent = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
        let mut file = tempfile::NamedTempFile::new_in(parent)?;
        if let Ok(meta) = fs::metadata(&path) {
            // A rename would silently ignore the read-only flag.
            if meta.permissions().readonly() {
                return Err(io::ErrorKind::PermissionDenied.into());
            }
            file.as_file().set_permissions(meta.permissions())?;
        }
        file.write_all(bytes)?;
        file.as_file().sync_all()?;
        if expected.is_some_and(|expected| fs::read(&path).ok() != *expected) {
            return Err(io::Error::other("it was edited during the switch. Please try again."));
        }
        file.persist(&path)?;
        Ok(())
    };
    write().map_err(|e| failed("write", path, e))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(unix)]
    use std::os::unix::fs::{PermissionsExt, symlink};
    #[cfg(windows)]
    use std::os::windows::fs::symlink_file as symlink;
    use std::{cell::RefCell, panic};
    use tempfile::TempDir;

    type Interrupt = (PathBuf, fn(&Path));
    thread_local!(static INTERRUPT: RefCell<Option<Interrupt>> = const { RefCell::new(None) });

    /// Lets a test act just before the app writes a file: crash, or edit the file.
    pub fn interrupt_if_requested(path: &Path) {
        if let Some((_, act)) = INTERRUPT.with_borrow_mut(|i| i.take_if(|(p, _)| p == path)) {
            act(path);
        }
    }

    struct Env {
        _tmp: TempDir,
        root: PathBuf,
        store: Store,
    }

    impl Env {
        /// `.env` holds "orig", `.env.dev` holds "dev", `.env.prod` holds "prod".
        fn new() -> Self {
            let tmp = TempDir::new().unwrap();
            let root = dunce::canonicalize(tmp.path()).unwrap();
            fs::create_dir(root.join("app")).unwrap();
            for (file, text) in [(".env", "orig"), (".env.dev", "dev"), (".env.prod", "prod")] {
                fs::write(root.join("app").join(file), text).unwrap();
            }
            let store = Store::open(root.join("data")).unwrap();
            let mut env = Self { _tmp: tmp, root, store };
            env.add(".env", &[".env.dev", ".env.prod"]).unwrap();
            env
        }
        fn path(&self, file: &str) -> PathBuf {
            self.root.join("app").join(file)
        }
        fn add(&mut self, base: &str, variants: &[&str]) -> Result<()> {
            let variants: Vec<_> = variants.iter().map(|v| self.path(v)).collect();
            self.store.add("app", &self.path(""), &self.path(base), &variants)
        }
        fn get(&self, file: &str) -> String {
            fs::read_to_string(self.path(file)).unwrap()
        }
        fn set(&self, file: &str, text: &str) {
            fs::write(self.path(file), text).unwrap();
        }
        fn original(&self) -> String {
            fs::read_to_string(self.root.join("data/0/original")).unwrap()
        }
        fn active(&self) -> String {
            active_label(&self.store.projects()[0])
        }
        /// "" is Original.
        fn try_switch(&mut self, to: &str, answer: Option<(Choice, &Edits)>) -> Result<Outcome> {
            let target = (!to.is_empty()).then(|| self.path(to));
            self.store.switch(0, target.as_deref(), answer)
        }
        fn switch(&mut self, to: &str) {
            assert!(matches!(self.try_switch(to, None), Ok(Outcome::Done)));
        }
        fn ask(&mut self, to: &str) -> Edits {
            match self.try_switch(to, None) {
                Ok(Outcome::Ask(edits)) => edits,
                _ => panic!("expected a question"),
            }
        }
        fn answer(&mut self, to: &str, choice: Choice) {
            let edits = self.ask(to);
            assert!(matches!(self.try_switch(to, Some((choice, &edits))), Ok(Outcome::Done)));
        }
        fn crash(&mut self, to: &str, before_writing: PathBuf) {
            INTERRUPT.set(Some((before_writing, |_| panic!("simulated crash"))));
            let died = panic::catch_unwind(panic::AssertUnwindSafe(|| self.try_switch(to, None))).is_err();
            assert!(died);
            self.reopen();
        }
        fn reopen(&mut self) {
            self.store = Store::open(self.root.join("data")).unwrap();
        }
    }

    #[cfg(unix)]
    fn mode(path: &Path) -> u32 {
        fs::metadata(path).unwrap().permissions().mode() & 0o777
    }
    #[cfg(unix)]
    fn chmod(path: &Path, mode: u32) {
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
    }
    /// Windows only knows read-only files.
    #[cfg(windows)]
    fn chmod(path: &Path, mode: u32) {
        let mut permissions = fs::metadata(path).unwrap().permissions();
        permissions.set_readonly(mode & 0o200 == 0);
        fs::set_permissions(path, permissions).unwrap();
    }

    #[test]
    fn only_one_copy_can_run() {
        let env = Env::new();
        let first = lock(&env.root).unwrap();
        assert!(lock(&env.root).unwrap_err().contains("already running"));
        drop(first);
        lock(&env.root).unwrap();
    }

    /// Windows refuses to replace a file that another program holds open without sharing it.
    #[cfg(windows)]
    #[test]
    fn a_base_file_in_use_is_left_alone() {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_SHARE_READ: u32 = 1;
        let mut env = Env::new();
        let open = fs::OpenOptions::new().read(true).share_mode(FILE_SHARE_READ).open(env.path(".env")).unwrap();
        assert!(env.try_switch(".env.dev", None).is_err());
        assert_eq!((env.get(".env"), env.active()), ("orig".into(), "Original".into()));
        drop(open);
        env.switch(".env.dev");
        assert_eq!(env.get(".env"), "dev");
    }

    #[test]
    fn replace_keeps_exact_bytes_and_permissions() {
        let env = Env::new();
        let file = env.path(".env");
        chmod(&file, 0o640);
        replace(&file, b"\xff\0\r\n").unwrap();
        assert_eq!(fs::read(&file).unwrap(), b"\xff\0\r\n");
        #[cfg(unix)]
        assert_eq!(mode(&file), 0o640);
        chmod(&file, 0o440);
        assert!(replace(&file, b"x").is_err());
        assert_eq!(fs::read(&file).unwrap(), b"\xff\0\r\n");
        assert_eq!(fs::read_dir(env.path("")).unwrap().count(), 3, "no temporary files left");
    }

    #[test]
    fn setup_survives_restart_and_is_private() {
        let mut env = Env::new();
        env.switch(".env.dev");
        env.reopen();
        assert_eq!(env.active(), ".env.dev");
        assert_eq!(env.store.last_switched().unwrap().id, 0);
        #[cfg(unix)]
        let data = env.root.join("data");
        #[cfg(unix)]
        assert_eq!((mode(&data), mode(&data.join("0"))), (0o700, 0o700));
        #[cfg(unix)]
        for file in ["projects.json", "0/original", "0/applied"] {
            assert_eq!(mode(&data.join(file)), 0o600);
        }
    }

    #[test]
    fn damaged_setup_is_reported_and_kept() {
        let env = Env::new();
        let file = env.root.join("data/projects.json");
        fs::write(&file, "{oops").unwrap();
        let error = Store::open(env.root.join("data")).err().unwrap();
        assert!(error.contains("projects.json"));
        assert_eq!(fs::read_to_string(&file).unwrap(), "{oops");
    }

    #[test]
    fn add_rejects_conflicts() {
        let mut env = Env::new();
        env.set("config.xml", "<a/>");
        env.set("config.prod.xml", "<b/>");
        symlink(env.path("config.xml"), env.path("link.xml")).unwrap();
        assert!(env.add("config.xml", &[]).is_err());
        assert!(env.add("missing", &["config.prod.xml"]).is_err());
        assert!(env.add("config.xml", &["config.xml"]).is_err());
        assert!(env.add("config.xml", &["link.xml"]).is_err());
        assert!(env.add("config.xml", &["config.prod.xml", "config.prod.xml"]).is_err());
        assert!(env.add(".env", &["config.xml"]).unwrap_err().contains("app"));
        assert_eq!(env.store.projects().len(), 1);
        env.add("config.xml", &["config.prod.xml"]).unwrap();
        let target = env.path("config.prod.xml");
        env.store.switch(1, Some(&target), None).ok().unwrap();
        assert_eq!((env.get("config.xml"), env.get(".env")), ("<b/>".into(), "orig".into()));
    }

    #[cfg(unix)] // Windows has no read-only folders.
    #[test]
    fn add_fails_if_original_cannot_be_saved() {
        let mut env = Env::new();
        env.set("a", "a");
        chmod(&env.root.join("data"), 0o500);
        let result = env.add("a", &[".env.dev"]);
        chmod(&env.root.join("data"), 0o700);
        assert!(result.is_err());
        assert_eq!(env.store.projects().len(), 1);
    }

    #[test]
    fn edit_and_remove_project() {
        let mut env = Env::new();
        let (dev, prod) = (env.path(".env.dev"), env.path(".env.prod"));
        env.switch(".env.dev");
        assert!(env.store.edit(0, "x", std::slice::from_ref(&prod)).is_err(), "active variant");
        assert!(env.store.edit(0, "x", &[]).is_err());
        assert!(env.store.edit(0, " ", std::slice::from_ref(&dev)).is_err());
        env.store.edit(0, "new", &[dev]).unwrap();
        assert_eq!(env.store.projects()[0].name, "new");
        assert_eq!(env.store.projects()[0].variants.len(), 1);
        assert!(prod.exists());

        env.store.remove(0).unwrap();
        assert_eq!(env.get(".env"), "dev");
        assert!(!env.root.join("data/0").exists());
        env.add(".env", &[".env.dev"]).unwrap();
        assert_eq!(env.store.projects()[0].id, 1, "ids are never reused");
    }

    #[test]
    fn switch_and_restore() {
        let mut env = Env::new();
        env.switch(".env.dev");
        assert_eq!((env.get(".env"), env.active()), ("dev".into(), ".env.dev".into()));
        env.switch(".env.prod");
        assert_eq!((env.get(".env"), env.original()), ("prod".into(), "orig".into()));
        env.set(".env.prod", "prod2");
        env.switch(".env.prod");
        assert_eq!(env.get(".env"), "prod2");
        env.switch("");
        assert_eq!((env.get(".env"), env.active()), ("orig".into(), "Original".into()));
        assert_eq!(env.get(".env.dev"), "dev");
    }

    #[test]
    fn edits_to_the_original_are_kept() {
        let mut env = Env::new();
        env.set(".env", "orig2");
        env.switch("");
        assert_eq!(env.get(".env"), "orig2");
        env.switch(".env.dev");
        env.switch("");
        assert_eq!(env.get(".env"), "orig2");
    }

    #[test]
    fn unsaved_edits_save_discard_cancel() {
        let mut env = Env::new();
        env.switch(".env.dev");
        env.set(".env", "edited");
        assert!(!env.ask(".env.prod").variant_changed);
        assert_eq!((env.get(".env"), env.active()), ("edited".into(), ".env.dev".into()), "cancel");
        env.answer(".env.prod", Choice::Save);
        assert_eq!((env.get(".env.dev"), env.get(".env")), ("edited".into(), "prod".into()));

        env.set(".env", "junk");
        env.answer("", Choice::Discard);
        assert_eq!((env.get(".env.prod"), env.get(".env")), ("prod".into(), "orig".into()));

        env.switch(".env.dev");
        env.set(".env", "same");
        env.answer(".env.dev", Choice::Save);
        assert_eq!((env.get(".env.dev"), env.get(".env")), ("same".into(), "same".into()));
        env.switch(".env.prod");
    }

    #[test]
    fn asks_again_if_files_change_during_the_question() {
        let mut env = Env::new();
        env.switch(".env.dev");
        env.set(".env", "one");
        let edits = env.ask(".env.prod");
        env.set(".env", "two");
        assert!(matches!(env.try_switch(".env.prod", Some((Choice::Discard, &edits))), Ok(Outcome::Ask(_))));
        assert_eq!(env.get(".env"), "two");
        env.set(".env.dev", "changed too");
        assert!(env.ask(".env.prod").variant_changed);
    }

    #[test]
    fn edits_made_during_a_switch_are_kept() {
        let mut env = Env::new();
        let edit: fn(&Path) = |path| fs::write(path, "late edit").unwrap();
        INTERRUPT.set(Some((env.path(".env"), edit)));
        assert!(env.try_switch(".env.dev", None).err().unwrap().contains("try again"));
        assert_eq!((env.get(".env"), env.active()), ("late edit".into(), "Original".into()));
        env.switch(".env.dev");
        for to in [".env.prod", ""] {
            INTERRUPT.set(Some((env.path(".env"), edit)));
            assert!(env.try_switch(to, None).is_err());
            assert_eq!((env.get(".env"), env.active()), ("late edit".into(), ".env.dev".into()));
            env.answer(".env.dev", Choice::Discard);
        }
        env.switch("");
        assert_eq!(env.get(".env"), "late edit");
    }

    #[test]
    fn failures_change_nothing() {
        let mut env = Env::new();
        env.switch(".env.dev");
        fs::remove_file(env.path(".env.prod")).unwrap();
        assert!(env.try_switch(".env.prod", None).err().unwrap().contains(".env.prod"));
        env.set(".env.prod", "prod");

        chmod(&env.path(".env"), 0o400);
        assert!(env.try_switch(".env.prod", None).is_err());
        assert!(env.try_switch("", None).is_err());
        assert_eq!((env.get(".env"), env.active()), ("dev".into(), ".env.dev".into()));
        chmod(&env.path(".env"), 0o600);

        let json = env.root.join("data/projects.json");
        chmod(&json, 0o400);
        assert!(env.try_switch("", None).is_err());
        assert_eq!((env.get(".env"), env.active()), ("dev".into(), ".env.dev".into()));
        chmod(&json, 0o600);

        env.set(".env", "edited");
        chmod(&env.path(".env.dev"), 0o400);
        let edits = env.ask(".env.prod");
        assert!(env.try_switch(".env.prod", Some((Choice::Save, &edits))).is_err());
        assert_eq!((env.get(".env"), env.active()), ("edited".into(), ".env.dev".into()));
        env.answer(".env.dev", Choice::Discard);
        env.switch("");

        chmod(&env.root.join("data/0/original"), 0o400);
        assert!(env.try_switch(".env.dev", None).is_err());
        assert_eq!((env.get(".env"), env.active()), ("orig".into(), "Original".into()));
    }

    #[test]
    fn crash_never_loses_the_original() {
        for step in ["data/0/original", "data/0/applied", "data/projects.json", "app/.env"] {
            let mut env = Env::new();
            env.crash(".env.dev", env.root.join(step));
            assert_eq!(env.get(".env"), "orig", "{step}");
            if env.active() == "Original" {
                env.switch(".env.dev");
            } else {
                env.answer(".env.dev", Choice::Discard);
            }
            env.switch("");
            assert_eq!(env.get(".env"), "orig", "{step}");
        }
        for step in ["app/.env", "data/projects.json"] {
            let mut env = Env::new();
            env.switch(".env.dev");
            env.crash("", env.root.join(step));
            assert_eq!(env.active(), ".env.dev", "{step}");
            if env.get(".env") == "orig" {
                env.answer(".env.prod", Choice::Discard);
            } else {
                env.switch(".env.prod");
            }
            env.switch("");
            assert_eq!(env.get(".env"), "orig", "{step}");
        }
    }

    #[test]
    fn keeps_symlinks_and_recreates_a_missing_base() {
        let mut env = Env::new();
        env.set("real", "orig");
        symlink(env.path("real"), env.path("link")).unwrap();
        env.add("link", &[".env.dev"]).unwrap();
        let dev = env.path(".env.dev");
        env.store.switch(1, Some(&dev), None).ok().unwrap();
        assert!(env.path("link").is_symlink());
        assert_eq!(env.get("real"), "dev");

        fs::remove_file(env.path(".env")).unwrap();
        env.switch("");
        assert_eq!(env.get(".env"), "orig");
        fs::remove_file(env.path(".env")).unwrap();
        env.switch(".env.dev");
        assert_eq!((env.get(".env"), env.original()), ("dev".into(), "orig".into()));
    }

    #[test]
    fn labels_add_the_folder_only_for_duplicates() {
        let project = Project {
            id: 0,
            name: "app".into(),
            folder: "/app".into(),
            base: "/app/.env".into(),
            variants: ["/app/dev", "/app/a/x", "/b/x", "/app/x"].map(PathBuf::from).to_vec(),
            active: None,
        };
        let labels: Vec<_> = project.variants.iter().map(|v| label(&project, v)).collect();
        assert_eq!(labels, ["dev", "x (a)", "x (/b)", "x (app)"]);
    }

    #[test]
    fn lists_dotfiles_but_not_folders() {
        let env = Env::new();
        fs::create_dir(env.path("src")).unwrap();
        let names: Vec<_> = list_files(&env.path("")).unwrap().iter().map(|p| file_name(p)).collect();
        assert_eq!(names, [".env", ".env.dev", ".env.prod"]);
    }
}
