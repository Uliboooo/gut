use std::{
    fmt::Display,
    fs,
    path::{Path, PathBuf},
};

#[derive(Debug)]
pub enum Error {
    Io(std::io::Error),
}

impl From<std::io::Error> for Error {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}

#[derive(Debug)]
pub struct File {
    name: String,
    files: Vec<File>,
}

impl File {
    fn p_vec2vec_file(value: Vec<PathBuf>) -> Vec<File> {
        value
            .iter()
            .map(|p| Self {
                name: p.as_path().to_string_lossy().to_string(),
                files: Vec::new(),
            })
            .collect::<Vec<_>>()
    }
}

impl File {
    pub fn load<P: AsRef<Path>>(root_path: P) -> Result<Self, Error> {
        let (dirs, f): (Vec<_>, Vec<_>) = fs::read_dir(&root_path)?
            .filter_map(|f| f.ok().map(|p| p.path()))
            .partition(|p| p.is_dir());
        let mut x = dirs
            .iter()
            .map(|p| Self::load(p))
            .filter_map(|f| f.ok())
            .collect::<Vec<_>>();
        let y = Self::p_vec2vec_file(f);
        let _lst = x.extend(y);
        Ok(Self {
            name: root_path.as_ref().to_string_lossy().to_string(),
            files: x,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gene_f_tree() {
        let c = std::env::current_dir().unwrap();
        let res = File::load(c);
        println!("{res:?}");
    }
}
