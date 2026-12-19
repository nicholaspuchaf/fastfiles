use crate::listing::Listing;
use std::path::PathBuf;

pub struct Tab {
    pub path: PathBuf,
    pub listing: Listing,
    previous: Vec<PathBuf>,
    next: Vec<PathBuf>,
}

impl Tab {
    pub fn new(path: PathBuf) -> Self {
        let mut tab = Self {
            path,
            listing: Listing::default(),
            previous: Vec::new(),
            next: Vec::new(),
        };
        tab.refresh();
        tab
    }

    pub fn refresh(&mut self) {
        self.listing.load(self.path.clone());
    }

    fn open(&mut self, path: PathBuf) {
        self.path = path;
        self.refresh();
    }

    pub fn navigate(&mut self, path: PathBuf) {
        if path == self.path {
            self.refresh();
            return;
        }
        // Abrir outra pasta depois de voltar inicia um novo caminho no histórico.
        self.next.clear();
        self.previous.push(self.path.clone());
        self.open(path);
    }

    pub fn can_back(&self) -> bool {
        !self.previous.is_empty()
    }
    pub fn can_forward(&self) -> bool {
        !self.next.is_empty()
    }

    pub fn back(&mut self) {
        if let Some(path) = self.previous.pop() {
            self.next.push(self.path.clone());
            self.open(path);
        }
    }

    pub fn forward(&mut self) {
        if let Some(path) = self.next.pop() {
            self.previous.push(self.path.clone());
            self.open(path);
        }
    }

    pub fn up(&mut self) {
        if let Some(parent) = self.path.parent() {
            self.navigate(parent.to_path_buf());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_tab_keeps_its_history() {
        let root = PathBuf::from("/");
        let mut first = Tab::new(root.clone());
        first.navigate(root.join("tmp"));
        let mut second = Tab::new(root.clone());
        second.back();
        second.up();
        assert_eq!(second.path, root);
        first.back();
        assert_eq!(first.path, root);
        first.refresh();
        first.forward();
        assert_eq!(first.path, root.join("tmp"));
    }

    #[test]
    fn navigating_after_back_discards_forward_history() {
        let mut tab = Tab::new(PathBuf::from("/tmp"));
        tab.up();
        tab.back();
        tab.navigate(PathBuf::from("/usr"));
        tab.forward();
        assert_eq!(tab.path, PathBuf::from("/usr"));
    }
}
