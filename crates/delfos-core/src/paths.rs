use std::path::{Path, PathBuf};

/// Canonical form of a path, to compare worktree folders.
///
/// On Windows the same folder can be spelled with 8.3 short names (`C:\Users\ALEXAN~1`) or long ones,
/// and `canonicalize` is what expands them. Its verbatim prefix (`\\?\`) is removed so the result can be
/// shown and compared with paths git writes. Paths that do not exist are returned as they are.
pub(crate) fn normalize(path: &Path) -> PathBuf {
    let Ok(canonical) = std::fs::canonicalize(path) else {
        return path.to_path_buf();
    };
    strip_verbatim(&canonical)
}

fn strip_verbatim(path: &Path) -> PathBuf {
    let text = path.to_string_lossy();
    if let Some(rest) = text.strip_prefix(r"\\?\UNC\") {
        PathBuf::from(format!(r"\\{rest}"))
    } else if let Some(rest) = text.strip_prefix(r"\\?\") {
        PathBuf::from(rest)
    } else {
        path.to_path_buf()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verbatim_prefixes_are_removed() {
        assert_eq!(strip_verbatim(Path::new(r"\\?\C:\repo")), PathBuf::from(r"C:\repo"));
        assert_eq!(
            strip_verbatim(Path::new(r"\\?\UNC\server\share")),
            PathBuf::from(r"\\server\share")
        );
        assert_eq!(strip_verbatim(Path::new("/home/repo")), PathBuf::from("/home/repo"));
    }

    #[test]
    fn missing_paths_are_kept() {
        let missing = Path::new("definitely/not/here");
        assert_eq!(normalize(missing), missing.to_path_buf());
    }
}
