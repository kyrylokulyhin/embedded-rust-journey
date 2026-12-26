use std::cmp::Reverse;
use std::{
    env, fs, io,
    path::{Path, PathBuf},
};

enum Entry {
    File { path: PathBuf, size: u64 },
    Dir { children: Vec<Entry> },
}

impl Entry {
    fn size(&self) -> u64 {
        match self {
            Entry::File { size, .. } => *size,
            Entry::Dir { children: c } => {
                let mut total = 0;
                for child in c {
                    total += child.size()
                }
                total
            }
        }
    }

    fn collect(&self, out: &mut Vec<(PathBuf, u64)>) {
        match self {
            Entry::File { path, size } => out.push((path.clone(), *size)),
            Entry::Dir { children } => {
                for child in children {
                    child.collect(out);
                }
            }
        }
    }
}

fn main() -> io::Result<()> {
    let arg = env::args().nth(1).expect("usage: diskscan <path>");
    let root = walk(Path::new(&arg))?;
    let root_size = root.size();
    let mut files: Vec<(PathBuf, u64)> = Vec::new();
    root.collect(&mut files);
    println!("Total size: {root_size}");
    files.sort_by_key(|file| Reverse(file.1));
    for (path, size) in files.into_iter().take(20) {
        println!("{size:>12}  {}", path.display());
    }
    Ok(())
}

fn walk(path: &Path) -> io::Result<Entry> {
    let mut tree: Vec<Entry> = Vec::new();
    if path.is_dir() {
        let path_meta = fs::symlink_metadata(path)?;
        for entry in std::fs::read_dir(path)? {
            let entry = entry?;
            let sub_path = entry.path();
            let entry_meta = fs::symlink_metadata(&sub_path)?;
            if entry_meta.file_type().is_symlink() {
                continue;
            }
            if sub_path.is_dir() {
                let child = walk(&sub_path)?;
                tree.push(child);
            } else {
                tree.push(Entry::File {
                    path: sub_path.to_path_buf(),
                    size: entry_meta.len(),
                });
            }
        }
        Ok(Entry::Dir { children: tree })
    } else {
        let path_meta = fs::symlink_metadata(path)?;
        Ok(Entry::File {
            path: path.to_path_buf(),
            size: path_meta.len(),
        })
    }
}
