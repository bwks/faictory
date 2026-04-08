use std::path::PathBuf;

pub struct GitRepo {
    pub path: PathBuf,
}

impl GitRepo {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }
}
