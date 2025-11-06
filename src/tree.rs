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
    fn p_vec2vec_file<S: Copy + AsRef<str>>(value: Vec<PathBuf>, ignore_exe: Vec<S>) -> Vec<File> {
        value
            .iter()
            .filter(|s| {
                !ignore_exe.iter().any(|p| {
                    let extension = s.extension().unwrap_or_default();
                    extension == p.as_ref()
                })
            })
            .map(|p| Self {
                name: p.as_path().to_string_lossy().to_string(),
                files: Vec::new(),
            })
            .collect::<Vec<_>>()
    }

    fn fmt_recursive(
        &self,
        f: &mut std::fmt::Formatter,
        prefix: &str,
        is_last: bool,
    ) -> std::fmt::Result {
        let current_prefix = if is_last { "└── " } else { "├── " };
        let display_name = PathBuf::from(&self.name)
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        writeln!(f, "{}{}{}", prefix, current_prefix, display_name)?;

        let child_prefix = if is_last {
            format!("{}   ", prefix)
        } else {
            format!("{}│  ", prefix)
        };

        let last_idx = self.files.len().saturating_sub(1);
        for (i, file) in self.files.iter().enumerate() {
            file.fmt_recursive(f, &child_prefix, i == last_idx)?;
        }
        Ok(())
    }
}

impl Display for File {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let display_name = PathBuf::from(&self.name)
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        writeln!(f, "{}", display_name)?; // Print the root name first
        let last_idx = self.files.len().saturating_sub(1);
        for (i, file) in self.files.iter().enumerate() {
            file.fmt_recursive(f, "", i == last_idx)?;
        }
        Ok(())
    }
}

impl File {
    pub fn load<P: AsRef<Path>, S: Copy + AsRef<str>>(
        root_path: P,
        ignore_exe: Vec<S>,
        ignore_folder: Vec<S>,
    ) -> Result<Self, Error> {
        let (dirs, f): (Vec<_>, Vec<_>) = fs::read_dir(&root_path)?
            .filter_map(|f| f.ok().map(|p| p.path()))
            .partition(|p| p.is_dir());
        let mut x = dirs
            .iter()
            .filter(|p| {
                !ignore_folder
                    .iter()
                    .any(|s| s.as_ref() == p.file_name().unwrap().to_str().unwrap())
            })
            .map(|p| Self::load(p, ignore_exe.clone(), ignore_folder.clone()))
            .filter_map(|f| f.ok())
            .collect::<Vec<_>>();
        let y = Self::p_vec2vec_file(f, ignore_exe.clone());

        x.extend(y);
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
        let res = File::load(c, vec![""], vec![""]);
        println!("{}", res.unwrap());
    }
    #[test]
    fn gene_f_tree_with_ignore_folder() {
        let c = std::env::current_dir().unwrap();
        let res = File::load(c, vec![""], vec!["target", ".git"]);
        println!("{}", res.unwrap());
    }

    #[test]
    fn gene_f_tree_with_ignore_exe() {
        let c = std::env::current_dir().unwrap();
        let res = File::load(c, vec!["md"], vec![""]);
        println!("{}", res.unwrap());
    }
}
