use super::*;

impl Page {
    pub(super) fn clear_selection(&mut self) {
        self.selected = None;
        self.selection.clear();
        self.selection_bytes = 0;
        self.anchor = None;
    }

    pub(crate) fn recount_selection(&mut self) {
        self.selection_bytes = self
            .tab
            .listing
            .entries
            .iter()
            .filter(|item| !item.is_dir && self.selection.contains(&item.path))
            .fold(0u64, |sum, item| sum.saturating_add(item.size));
    }

    pub(crate) fn include_entry(&mut self, index: usize) {
        let entry = &self.tab.listing.entries[index];
        if self.selection.insert(entry.path.clone()) && !entry.is_dir {
            self.selection_bytes = self.selection_bytes.saturating_add(entry.size);
        }
    }

    pub(super) fn position(&self, visible: &[usize], path: Option<&PathBuf>) -> Option<usize> {
        let path = path?;
        visible
            .iter()
            .position(|&index| &self.tab.listing.entries[index].path == path)
    }

    fn select_row(&mut self, visible: &[usize], row: usize, control: bool, shift: bool) {
        let Some(&index) = visible.get(row) else {
            return;
        };
        let path = self.tab.listing.entries[index].path.clone();
        if !control {
            self.selection.clear();
            self.selection_bytes = 0;
        }
        if shift {
            // A seleção acompanha a ordem exibida, inclusive com filtro e ordenação reversa.
            let start = self.position(visible, self.anchor.as_ref()).unwrap_or(row);
            self.anchor.get_or_insert_with(|| path.clone());
            for &i in &visible[start.min(row)..=start.max(row)] {
                self.include_entry(i);
            }
        } else {
            self.anchor = Some(path.clone());
            if control && self.selection.remove(&path) {
                let removed = &self.tab.listing.entries[index];
                if !removed.is_dir {
                    self.selection_bytes = self.selection_bytes.saturating_sub(removed.size);
                }
                self.selected = self.selection.iter().next().cloned();
                return;
            }
            self.include_entry(index);
        }
        self.selected = Some(path);
    }
}

impl Explorer {
    pub(super) fn select(&mut self, row: usize, control: bool, shift: bool) {
        self.pages[self.active].select_row(&self.visible, row, control, shift);
        #[cfg(target_os = "linux")]
        if let Some(picker) = &mut self.linux.picker {
            let page = &self.pages[self.active];
            if picker.mode == crate::linux::picker::Mode::Save {
                if let Some(entry) = page.selected.as_ref().and_then(|p| {
                    page.tab
                        .listing
                        .entries
                        .iter()
                        .find(|e| e.path == *p && !e.is_dir)
                }) {
                    picker.name = entry.name.clone();
                    picker.overwrite = None;
                    picker.typing = true;
                }
            }
        }
        self.editing = None;
    }

    pub(super) fn select_all(&mut self) {
        let page = &mut self.pages[self.active];
        page.clear_selection();
        if let Some(last) = self.visible.len().checked_sub(1) {
            page.select_row(&self.visible, 0, false, false);
            page.select_row(&self.visible, last, false, true);
        }
    }

    pub(super) fn move_cursor(&mut self, key: &str, shift: bool) -> bool {
        if self.visible.is_empty()
            || !matches!(key, "home" | "end" | "left" | "right" | "up" | "down")
        {
            return false;
        }
        let columns = self.columns().max(1);
        let page = &self.pages[self.active];
        let current = page.position(&self.visible, page.selected.as_ref());
        let last = self.visible.len() - 1;
        let row = match key {
            "home" => 0,
            "end" => last,
            "up" => current.map_or(last, |i| i.saturating_sub(columns)),
            "down" => current.map_or(0, |i| (i + columns).min(last)),
            "left" => current.map_or(last, |i| i.saturating_sub(1)),
            _ => current.map_or(0, |i| (i + 1).min(last)),
        };
        self.select(row, false, shift);
        self.pages[self.active]
            .scroll
            .scroll_to_item(row / columns, ScrollStrategy::Nearest);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::Page;
    use rustfiles::listing::Entry;
    use std::path::PathBuf;

    #[test]
    fn range_uses_visible_order_and_control_toggles() {
        let mut page = Page::new(std::env::temp_dir(), false);
        page.tab.listing.entries = ["a", "b", "c", "d"]
            .into_iter()
            .map(|name| Entry {
                path: PathBuf::from(name),
                name: name.to_owned(),
                is_dir: false,
                size: 42,
                modified: None,
            })
            .collect();
        let visible = [3, 2, 0];
        page.select_row(&visible, 0, false, false);
        page.select_row(&visible, 2, false, true);
        assert_eq!(page.selection.len(), 3);
        assert_eq!(page.selection_bytes, 126);
        assert!(!page.selection.contains(std::path::Path::new("b")));
        page.select_row(&visible, 1, false, true);
        assert_eq!(page.selection.len(), 2);
        page.select_row(&visible, 0, true, false);
        assert_eq!(page.selected, Some(PathBuf::from("c")));
        page.select_row(&visible, 1, true, false);
        assert!(page.selection.is_empty());
        assert_eq!(page.selection_bytes, 0);
        assert!(page.selected.is_none());
    }
}
