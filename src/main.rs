mod tree;

use std::{io::Write, path::PathBuf};

use clap::Parser;

#[derive(Debug, Parser)]
#[command(
    name = "gute",
    version,
    about = "export file tree and codebase to one string for AI."
)]
struct Cli {
    #[arg(help = "specialy path")]
    path: Option<String>,

    #[arg(short = 'e', long = "ignore-ext")]
    ignore_exe: Option<Vec<String>>,

    #[arg(short = 'f', long = "ignore-dir")]
    ignore_folders: Option<Vec<String>>,

    #[arg(short = 'o', long = "out")]
    out: Option<String>,
}

#[derive(Debug)]
enum Error {
    Io(std::io::Error),
}

impl From<std::io::Error> for Error {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}

fn main() -> Result<(), Error> {
    let cli = Cli::parse();

    let root_path = match cli.path {
        Some(p) => PathBuf::from(p),
        None => std::env::current_dir()?,
    };

    let ignore_exe = cli.ignore_exe.unwrap_or_default();
    let mut ignore_folders = cli.ignore_folders.unwrap_or_default();
    ignore_folders.push(".git".to_string());
    // ignore_folders.push("target".to_string());

    let tree = tree::File::load(root_path.clone(), &ignore_exe, &ignore_folders)?;
    let flatten = tree.flatten();
    let mut files = String::new();
    for p in flatten {
        if p.is_file() {
            let src_path = p.clone();
            let p_p = p.strip_prefix(&root_path).unwrap_or(&p);
            let b = std::fs::read(src_path)?;
            let c = String::from_utf8_lossy(&b);
            // println!("{:?}", src_path);
            let res = format!("-----\n{}\n-----\n{}\n", p_p.to_string_lossy(), c);
            files.push_str(res.as_str());
        }
    }

    let res = format!("{}\n{}", tree, files);

    Ok(match cli.out {
        Some(v) => {
            let mut f = std::fs::OpenOptions::new()
                .write(true)
                .truncate(true)
                .create(true)
                .open(v)?;
            f.write_all(res.as_bytes())?;
        }
        None => println!("{res}"),
    })
}
