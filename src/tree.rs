use std::{
    fmt::Display,
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Debug)]
pub struct File {
    pub path: PathBuf,
    pub files: Vec<File>,
    // pub content: String,
}

impl File {
    fn p_vec2vec_file<S: AsRef<str>>(
        value: Vec<PathBuf>,
        ignore_exe: &[S],
    ) -> Result<Vec<File>, io::Error> {
        Ok(value
            .iter()
            .filter(|s| {
                !ignore_exe.iter().any(|p| {
                    let extension = s.extension().unwrap_or_default();
                    extension == p.as_ref()
                })
            })
            .map(|p| Self {
                path: p.as_path().to_path_buf(),
                files: Vec::new(),
                // content: fs::read_to_string(p.as_path()).unwrap_or_default(),
            })
            .collect::<Vec<_>>())
    }

    fn fmt_recursive(
        &self,
        f: &mut std::fmt::Formatter,
        prefix: &str,
        is_last: bool,
    ) -> std::fmt::Result {
        let current_prefix = if is_last { "└── " } else { "├── " };
        let display_name = PathBuf::from(&self.path)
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

    pub fn flatten(&self) -> Vec<PathBuf> {
        let mut res = vec![self.path.clone()];
        // if !self.content.is_empty() {
        //     res.push((self.name.clone(), self.content.clone()));
        // }
        for f in &self.files {
            res.extend(f.flatten());
        }
        res
    }
}

impl Display for File {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let display_name = PathBuf::from(&self.path)
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        writeln!(f, "{}", display_name)?; // Print the root name first
        let last_idx = self.files.len().checked_sub(1).unwrap_or(0);
        for (i, file) in self.files.iter().enumerate() {
            file.fmt_recursive(f, "", i == last_idx)?;
        }
        Ok(())
    }
}

impl File {
    pub fn load<P, S>(
        root_path: P,
        ignore_exe: &Vec<S>,
        ignore_folder: &Vec<S>,
    ) -> Result<Self, io::Error>
    where
        P: AsRef<Path>,
        S: AsRef<str>,
    {
        let (dirs, f): (Vec<_>, Vec<_>) = fs::read_dir(&root_path)?
            .filter_map(|f| f.ok().map(|p| p.path()))
            .partition(|p| p.is_dir());
        let mut x = dirs
            .iter()
            .filter(|p| {
                !ignore_folder
                    .iter()
                    .any(|s| s.as_ref() == p.file_name().unwrap().to_string_lossy())
            })
            .map(|p| Self::load(p.as_path(), ignore_exe, ignore_folder))
            .filter_map(|f| f.ok())
            .collect::<Vec<_>>();
        let y = Self::p_vec2vec_file(f, ignore_exe)?;

        x.extend(y);
        Ok(Self {
            path: root_path.as_ref().to_path_buf(),
            files: x,
            // content: fs::read_to_string(root_path.as_ref()).unwrap_or_default(),
        })
    }
}

// #[cfg(test)]
// mod tests {
//     use super::*;

//     #[test]
//     fn gene_f_tree() {
//         let c = std::env::current_dir().unwrap();
//         let res = File::load(c, &vec![""], &vec![""]);
//         println!("{}", res.unwrap());
//     }
//     #[test]
//     fn gene_f_tree_with_ignore_folder() {
//         let c = std::env::current_dir().unwrap();
//         let res = File::load(c, &vec![""], &vec!["target", ".git"]);
//         println!("{}", res.unwrap());
//     }

//     #[test]
//     fn gene_f_tree_with_ignore_exe() {
//         let c = std::env::current_dir().unwrap();
//         let res = File::load(c, &vec!["md"], &vec![""]);
//         println!("{}", res.unwrap());
//     }
// }
