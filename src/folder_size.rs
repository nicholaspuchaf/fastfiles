use super::*;
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
use std::sync::{Arc, Weak};

pub struct FolderSize {
    pub path: PathBuf,
    pub result: Option<Size>,
    lifetime: Arc<()>,
}

#[derive(Default)]
pub struct Size {
    pub bytes: u64,
    pub errors: usize,
}

fn measure(root: PathBuf, lifetime: Weak<()>) -> Option<Size> {
    // Montagens bind podem expor uma mesma pasta dentro dela própria.
    #[cfg(unix)]
    let mut visited = HashSet::new();
    #[cfg(unix)]
    if let Ok(metadata) = fs::metadata(&root) {
        visited.insert((metadata.dev(), metadata.ino()));
    }
    let mut folders = vec![root];
    let mut size = Size::default();
    while let Some(path) = folders.pop() {
        if lifetime.strong_count() == 0 {
            return None;
        }
        let Ok(children) = fs::read_dir(path) else {
            size.errors += 1;
            continue;
        };
        for child in children {
            if lifetime.strong_count() == 0 {
                return None;
            }
            // DirEntry::metadata consulta o próprio link, evitando ciclos.
            let Ok(child) = child else {
                size.errors += 1;
                continue;
            };
            let Ok(metadata) = child.metadata() else {
                size.errors += 1;
                continue;
            };
            #[cfg(unix)]
            let descend = metadata.is_dir() && visited.insert((metadata.dev(), metadata.ino()));
            #[cfg(windows)]
            let descend = {
                use std::os::windows::fs::MetadataExt;
                metadata.is_dir() && metadata.file_attributes() & 0x400 == 0
            };
            if descend {
                folders.push(child.path());
            } else if metadata.is_file() {
                size.bytes = size.bytes.saturating_add(metadata.len());
            }
        }
    }
    Some(size)
}

impl Explorer {
    pub(crate) fn sync_folder_size(&mut self) {
        let page = &self.pages[self.active];
        let path = page.selected.as_ref().unwrap_or(&page.tab.path);
        if !self.prefs.details
            || self
                .folder_size
                .as_ref()
                .is_some_and(|job| job.path != *path)
        {
            self.folder_size = None;
        }
    }

    pub(crate) fn toggle_folder_size(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        if self
            .folder_size
            .as_ref()
            .is_some_and(|job| job.result.is_none())
        {
            self.folder_size = None;
            cx.notify();
            return;
        }
        let lifetime = Arc::new(());
        let token = Arc::downgrade(&lifetime);
        self.folder_size = Some(FolderSize {
            path: path.clone(),
            result: None,
            lifetime,
        });
        let worker = token.clone();
        let task = cx
            .background_executor()
            .spawn(async move { measure(path, worker) });
        cx.spawn(async move |view, cx| {
            let result = task.await;
            let _ = view.update(cx, |app, cx| {
                if let Some(job) = &mut app.folder_size {
                    if token.ptr_eq(&Arc::downgrade(&job.lifetime)) {
                        job.result = result;
                        cx.notify();
                    }
                }
            });
        })
        .detach();
        cx.notify();
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::measure;
    use std::{fs, os::unix::fs::symlink, sync::Arc};

    #[test]
    fn size_skips_links_and_honors_cancellation() {
        let root = tempfile::tempdir().unwrap();
        let folder = root.path().join("dir");
        fs::create_dir(&folder).unwrap();
        fs::write(folder.join("a"), b"abc").unwrap();
        fs::write(root.path().join("b"), b"de").unwrap();
        symlink(root.path(), folder.join("loop")).unwrap();
        let token = Arc::new(());
        let size = measure(root.path().to_owned(), Arc::downgrade(&token)).unwrap();
        assert_eq!(size.bytes, 5);
        assert_eq!(size.errors, 0);
        let weak = Arc::downgrade(&token);
        drop(token);
        assert!(measure(root.path().to_owned(), weak).is_none());
    }
}
