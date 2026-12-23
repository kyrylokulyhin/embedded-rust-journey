enum Entry {
    File { size: u64 },
    Dir { children: Vec<Entry> },
}

impl Entry {
    fn size(&self) -> u64 {
        match self {
            Entry::File { size: s } => *s,
            Entry::Dir { children: c } => {
                let mut total = 0;
                for child in c {
                    total += child.size()
                }
                total
            }
        }
    }
}

fn main() {}

fn walk(path: &Path) -> io::Result<Entry> {}
