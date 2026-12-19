// Números de qualquer comprimento são comparados sem conversão para inteiros.
// Os zeros à esquerda só desempatarão depois da comparação do nome completo.
use crate::listing::Entry;
use std::cmp::Ordering;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum SortKey {
    #[default]
    Name,
    Size,
    Kind,
    Modified,
}

fn digits(bytes: &[u8]) -> (&[u8], &[u8]) {
    let end = bytes.iter().take_while(|b| b.is_ascii_digit()).count();
    let zeros = bytes[..end].iter().take_while(|&&b| b == b'0').count();
    (&bytes[zeros..end], &bytes[end..])
}

fn natural(left: &str, right: &str) -> Ordering {
    let (mut a, mut b) = (left.as_bytes(), right.as_bytes());
    while let (Some(&x), Some(&y)) = (a.first(), b.first()) {
        if x.is_ascii_digit() && y.is_ascii_digit() {
            let (n, rest_a) = digits(a);
            let (m, rest_b) = digits(b);
            let cmp = n.len().cmp(&m.len()).then_with(|| n.cmp(m));
            if cmp != Ordering::Equal {
                return cmp;
            }
            (a, b) = (rest_a, rest_b);
        } else if x != y {
            return x.cmp(&y);
        } else {
            a = &a[1..];
            b = &b[1..];
        }
    }
    a.len()
        .cmp(&b.len())
        .then_with(|| left.len().cmp(&right.len()))
}

#[derive(Eq, PartialEq)]
struct Name(bool, String);

impl Ord for Name {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0
            .cmp(&other.0)
            .then_with(|| natural(&self.1, &other.1))
            .then_with(|| self.1.cmp(&other.1))
    }
}
impl PartialOrd for Name {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub(crate) fn sort_entries(entries: &mut [Entry]) {
    entries.sort_by_cached_key(|entry| Name(!entry.is_dir, entry.name.to_lowercase()));
}

// O trabalhador entrega nomes em ordem natural e pastas primeiro. Ordenar apenas
// os índices visíveis preserva essa ordem para os empates e para a próxima busca.
pub fn visible(
    entries: &[Entry],
    query: &str,
    hidden: bool,
    sort: SortKey,
    reverse: bool,
    loading: bool,
) -> Vec<usize> {
    let query = query.to_lowercase();
    let mut indices: Vec<_> = (0..entries.len())
        .filter(|&i| {
            let name = &entries[i].name;
            (hidden || !name.starts_with('.'))
                && (query.is_empty() || name.to_lowercase().contains(&query))
        })
        .collect();
    if loading || (sort == SortKey::Name && !reverse) {
        return indices;
    }
    let split = indices.partition_point(|&i| entries[i].is_dir);
    let (folders, files) = indices.split_at_mut(split);
    for (is_folder, group) in [(true, folders), (false, files)] {
        match sort {
            SortKey::Name => (),
            SortKey::Modified => group.sort_by_key(|&i| entries[i].modified),
            SortKey::Size | SortKey::Kind if is_folder => continue,
            SortKey::Size => group.sort_by_key(|&i| entries[i].size),
            SortKey::Kind => group.sort_by_cached_key(|&i| {
                entries[i]
                    .path
                    .extension()
                    .unwrap_or_default()
                    .to_ascii_lowercase()
            }),
        }
        if reverse {
            group.reverse();
        }
    }
    indices
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numbers_and_columns_keep_directories_first() {
        let mut entries: Vec<_> = ["10.txt", "2.txt", "a.zip", ".hidden", "z"]
            .iter()
            .enumerate()
            .map(|(i, &name)| Entry {
                path: name.into(),
                name: name.into(),
                size: i as u64,
                modified: Some(std::time::UNIX_EPOCH + std::time::Duration::from_secs(i as u64)),
                is_dir: name == "z",
            })
            .collect();
        sort_entries(&mut entries);
        let names = |key, reverse| {
            visible(&entries, "", false, key, reverse, false)
                .into_iter()
                .map(|i| entries[i].name.as_str())
                .collect::<Vec<_>>()
        };
        assert_eq!(
            names(SortKey::Name, false),
            ["z", "2.txt", "10.txt", "a.zip"]
        );
        assert_eq!(
            names(SortKey::Kind, false),
            ["z", "2.txt", "10.txt", "a.zip"]
        );
        assert_eq!(
            names(SortKey::Size, false),
            ["z", "10.txt", "2.txt", "a.zip"]
        );
        assert_eq!(
            names(SortKey::Modified, true),
            ["z", "a.zip", "2.txt", "10.txt"]
        );
        assert_eq!(
            visible(&entries, "HID", true, SortKey::Name, false, false),
            [1]
        );
        assert_eq!(natural("x0002", "x10"), Ordering::Less);
        assert_eq!(natural("x2", "x0002"), Ordering::Less);
        assert_eq!(
            natural("x99999999999999999999999999", "x10"),
            Ordering::Greater
        );
    }
}
