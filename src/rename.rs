//! Prévia de renomeação. Planejar só lê metadados. Cada destino precisa
//! estar livre desde o início para que a fila execute em qualquer ordem.
//! O motor repete a garantia de exclusividade na hora do rename.

use crate::locale::tr;
use crate::operations::{exists, Operation};
use std::collections::{HashMap, HashSet};
#[cfg(unix)]
use std::ffi::OsString;
#[cfg(unix)]
use std::os::unix::ffi::OsStringExt;
use std::path::{Path, PathBuf};

#[derive(Default, Debug)]
pub struct RenamePlan {
    /// Uma linha por origem, inclusive se o padrão conservar o nome.
    pub changes: Vec<(PathBuf, PathBuf)>,
    pub errors: Vec<String>,
}

impl RenamePlan {
    pub fn new(sources: &[PathBuf], pattern: &str, find: &str, replacement: &str) -> Self {
        let mut plan = Self::default();
        if sources.is_empty() {
            plan.errors.push(tr("Selecione pelo menos um item.").into());
            return plan;
        }
        let parts = match parse(pattern) {
            Ok(parts) => parts,
            Err(error) => {
                plan.errors.push(error);
                plan.changes = sources
                    .iter()
                    .map(|source| (source.clone(), source.clone()))
                    .collect();
                return plan;
            }
        };

        // Resolver o pai uma única vez por diretório. O último componente
        // pode ser um link simbólico quebrado que ainda deve ser renomeável.
        let mut parents = HashMap::new();
        let mut selected = HashSet::new();
        let mut destinations = HashSet::new();
        for (index, source) in sources.iter().enumerate() {
            let target = match project(source, &parts, index + 1, find, replacement) {
                Ok(target) => target,
                Err(error) => {
                    plan.errors.push(format!("{} · {error}", source.display()));
                    plan.changes.push((source.clone(), source.clone()));
                    continue;
                }
            };
            let parent = source.parent().expect("project validou o nome");
            let resolved = parents
                .entry(parent)
                .or_insert_with(|| parent.canonicalize().unwrap_or_else(|_| parent.to_owned()));
            let from = resolved.join(source.file_name().unwrap());
            let to = resolved.join(target.file_name().unwrap());
            if !selected.insert(from) {
                plan.errors.push(crate::localized!(
                    "Origem repetida: {}",
                    "Repeated source: {}",
                    source.display()
                ));
            }
            if !destinations.insert(to) {
                plan.errors.push(crate::localized!(
                    "Destino repetido: {}",
                    "Repeated destination: {}",
                    target.display()
                ));
            } else if source != &target {
                match exists(&target) {
                    Ok(true) => plan.errors.push(crate::localized!(
                        "Destino ocupado: {}",
                        "Destination taken: {}",
                        target.display()
                    )),
                    Err(error) => plan.errors.push(format!("{} · {error}", target.display())),
                    Ok(false) => {}
                }
            }
            plan.changes.push((source.clone(), target));
        }
        let original: HashSet<_> = sources.iter().map(PathBuf::as_path).collect();
        for (parent, resolved) in parents {
            if parent.ancestors().any(|path| original.contains(path))
                || resolved.ancestors().any(|path| selected.contains(path))
            {
                plan.errors
                    .push(tr("Renomeie a pasta e seus itens em lotes separados.").into());
                break;
            }
        }
        plan
    }

    pub fn operations(&self) -> Result<Vec<Operation>, String> {
        if let Some(error) = self.errors.first() {
            return Err(error.clone());
        }
        let operations: Vec<_> = self
            .changes
            .iter()
            .filter(|(source, target)| source != target)
            .map(|(source, target)| Operation::Rename(source.clone(), target.clone()))
            .collect();
        if operations.is_empty() {
            return Err(tr("O padrão mantém todos os nomes.").into());
        }
        Ok(operations)
    }
}

enum Part<'a> {
    Text(&'a str),
    Name,
    Extension,
    Number(usize),
}

fn parse(mut pattern: &str) -> Result<Vec<Part<'_>>, String> {
    let mut parts = Vec::new();
    while let Some(start) = pattern.find(['{', '}']) {
        let (text, rest) = pattern.split_at(start);
        let Some((field, tail)) = rest.strip_prefix('{').and_then(|s| s.split_once('}')) else {
            return Err(tr("Confira as chaves do padrão.").into());
        };
        parts.push(Part::Text(text));
        parts.push(match field {
            "nome" | "name" => Part::Name,
            "ext" => Part::Extension,
            "n" => Part::Number(1),
            _ => {
                let width = field
                    .strip_prefix("n:")
                    .and_then(|s| s.parse::<usize>().ok())
                    .filter(|width| (1..=20).contains(width))
                    .ok_or_else(|| {
                        crate::localized!(
                            "Campo inválido: {{{field}}}",
                            "Invalid field: {{{field}}}"
                        )
                    })?;
                Part::Number(width)
            }
        });
        pattern = tail;
    }
    parts.push(Part::Text(pattern));
    Ok(parts)
}

fn project(
    source: &Path,
    parts: &[Part<'_>],
    number: usize,
    find: &str,
    replacement: &str,
) -> Result<PathBuf, String> {
    let name = source
        .file_name()
        .ok_or(tr("Origem inválida."))?
        .as_encoded_bytes();
    let metadata = source
        .symlink_metadata()
        .map_err(|error| error.to_string())?;
    let stem = if metadata.is_dir() {
        name
    } else {
        source.file_stem().unwrap().as_encoded_bytes()
    };
    let extension = &name[stem.len()..];
    let mut result = Vec::new();
    for part in parts {
        match part {
            Part::Text(text) => result.extend(text.as_bytes()),
            Part::Extension => result.extend(extension),
            Part::Number(width) => result.extend(format!("{number:0width$}").as_bytes()),
            Part::Name => append_name(&mut result, stem, find.as_bytes(), replacement.as_bytes()),
        }
        if result.len() > 255 {
            return Err(tr("O nome excede 255 bytes.").into());
        }
    }
    if result.is_empty()
        || matches!(result.as_slice(), b"." | b"..")
        || result
            .iter()
            .any(|byte| matches!(*byte, b'/' | 0 | b'\n' | b'\r'))
    {
        return Err(tr("O padrão gera um nome inválido.").into());
    }
    #[cfg(unix)]
    let name = OsString::from_vec(result);
    #[cfg(windows)]
    let name = {
        let name = String::from_utf8(result).map_err(|_| tr("Nome inválido."))?;
        if name.contains(['\\', ':']) {
            return Err(tr("Nome inválido.").into());
        }
        name
    };
    Ok(source.with_file_name(name))
}

// A substituição literal trabalha sobre bytes para preservar nomes não UTF-8.
// O texto inserido nunca é reprocessado como parte do padrão.
fn append_name(output: &mut Vec<u8>, mut name: &[u8], find: &[u8], replacement: &[u8]) {
    if !find.is_empty() {
        while let Some(index) = name.windows(find.len()).position(|part| part == find) {
            output.extend(&name[..index]);
            output.extend(replacement);
            name = &name[index + find.len()..];
        }
    }
    output.extend(name);
}
