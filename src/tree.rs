use std::{fs, path::Path};

pub enum Error {
    Io(std::io::Error),
}

pub struct File {
    name: String,
    files: Vec<File>,
}

impl File {
    pub fn load<P: AsRef<Path>>(root_path: P) -> Result<Self, Error> {
        let file_lst = fs::read_dir(root_path);
        todo!()
    }
}
