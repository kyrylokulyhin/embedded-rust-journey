enum Entry {
    File { size: u64 },
    Dir { children: Vec<Entry> },
}

impl Entry {
    fn size(&self) -> u64 {
        match self {
            Entry::File => self.size,
            Entry::Dir => {
                let mut total = self.size;
                for child in self.children {
                    total += child.size()
                }
                total
            }
        }
    }
}

fn main() {}
