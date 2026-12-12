use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, env, fs, io, path::PathBuf};

#[derive(Default, Serialize, Deserialize)]
pub struct Entry {
    pub folder: Option<PathBuf>,
    pub completed: bool,
    pub tasks: Vec<String>,
}

#[derive(Default, Serialize, Deserialize)]
pub struct Workspace {
    pub selected: String,
    pub projects: BTreeMap<String, Entry>,
}

impl Workspace {
    fn file() -> io::Result<PathBuf> {
        let base = env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| env::var_os("HOME").map(|p| PathBuf::from(p).join(".config")))
            .ok_or_else(|| io::Error::other("No settings directory"))?;
        Ok(base.join("precheck/workspace.json"))
    }

    pub fn load() -> io::Result<Self> {
        match fs::read(Self::file()?) {
            Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e),
        }
    }

    pub fn save(&self) -> io::Result<()> {
        let path = Self::file()?;
        fs::create_dir_all(path.parent().unwrap())?;
        let temp = path.with_extension(format!("{}.tmp", std::process::id()));
        fs::write(&temp, serde_json::to_vec_pretty(self)?)?;
        fs::rename(temp, path)
    }
}
