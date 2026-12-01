use std::path::{Component, Path, PathBuf};

pub fn sanitize(name: &str) -> Option<PathBuf> {
    let path: PathBuf = Path::new(&name.replace('\\', "/"))
        .components()
        .filter_map(|component| match component {
            Component::Normal(part) => Some(part),
            _ => None,
        })
        .collect();
    (!path.as_os_str().is_empty()).then_some(path)
}
