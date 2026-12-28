use std::path::{Path, PathBuf};
use std::{fs, io};

use anyhow::Context;
use directories::ProjectDirs;
use interprocess::local_socket::Name;

const FOLDER: &str = "HYTTE_FOLDER";

#[derive(Clone, Debug)]
pub struct Place(PathBuf);

impl Place {
    pub fn find() -> anyhow::Result<Self> {
        if let Some(path) = std::env::var_os(FOLDER) {
            return Ok(Self(path.into()));
        }
        let folders = ProjectDirs::from("", "", "hytte").context("find your home folder")?;
        Ok(Self(folders.data_local_dir().to_owned()))
    }

    #[must_use]
    pub const fn new(folder: PathBuf) -> Self {
        Self(folder)
    }

    pub fn create(&self) -> io::Result<()> {
        create_private_folder(&self.0)
    }

    #[must_use]
    pub fn database(&self) -> PathBuf {
        self.0.join("hytte.db")
    }

    #[must_use]
    pub fn lock(&self) -> PathBuf {
        self.0.join("daemon.lock")
    }

    #[cfg(unix)]
    pub(crate) fn socket(&self) -> io::Result<Name<'static>> {
        use interprocess::local_socket::{GenericFilePath, ToFsName};

        self.0.join("daemon.sock").to_fs_name::<GenericFilePath>()
    }

    #[cfg(windows)]
    pub(crate) fn socket(&self) -> io::Result<Name<'static>> {
        use interprocess::local_socket::{GenericNamespaced, ToNsName};

        let name = self.0.to_string_lossy().replace('\\', "/");
        name.to_ns_name::<GenericNamespaced>()
    }
}

#[cfg(unix)]
fn create_private_folder(folder: &Path) -> io::Result<()> {
    use std::os::unix::fs::DirBuilderExt;

    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(folder)
}

#[cfg(windows)]
fn create_private_folder(folder: &Path) -> io::Result<()> {
    fs::create_dir_all(folder)
}
