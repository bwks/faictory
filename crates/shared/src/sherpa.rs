use std::path::PathBuf;

pub struct SherpaClient {
    pub work_dir: PathBuf,
}

impl SherpaClient {
    pub fn new(work_dir: PathBuf) -> Self {
        Self { work_dir }
    }
}
