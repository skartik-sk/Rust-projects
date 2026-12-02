#[allow(unused_imports)]
use crate::{deterministic_bytes, fnv1a64, xorshift64};
#[allow(unused_imports)]
use std::{
    fs, io,
    path::{Path, PathBuf},
};
#[allow(unused_imports)]
use tempfile::TempDir;

#[derive(Debug)]
pub struct TempFixture {
    _temp_dir: TempDir,
    path: PathBuf,
}
impl TempFixture {
    pub fn new(name: impl AsRef<Path>) -> io::Result<Self> {
        let temp_dir = tempfile::tempdir()?;
        let path = temp_dir.path().join(name);
        fs::create_dir_all(&path)?;

        Ok(Self {
            _temp_dir: temp_dir,
            path,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}
