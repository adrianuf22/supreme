use std::fs;
use std::path::{Path, PathBuf};

/// Names never shown in the folder tree.
const HIDDEN: &[&str] = &[".git"];

/// A folder tree node. Directory children are read lazily, on first expand.
pub struct Node {
    pub path: PathBuf,
    pub name: String,
    pub is_dir: bool,
    pub children: Option<Vec<Node>>,
}

impl Node {
    pub fn new(path: &Path) -> Self {
        Self {
            path: path.to_path_buf(),
            name: path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| path.display().to_string()),
            is_dir: path.is_dir(),
            children: None,
        }
    }

    pub fn children(&mut self) -> &mut Vec<Node> {
        let path = &self.path;
        self.children.get_or_insert_with(|| read_children(path))
    }
}

pub fn read_children(dir: &Path) -> Vec<Node> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut nodes: Vec<Node> = entries
        .filter_map(Result::ok)
        .filter(|e| !HIDDEN.contains(&e.file_name().to_string_lossy().as_ref()))
        .map(|e| Node::new(&e.path()))
        .collect();
    nodes.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    nodes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dirs_first_case_insensitive_hides_git() {
        let dir = std::env::temp_dir().join(format!("supreme-tree-{}", std::process::id()));
        fs::create_dir_all(dir.join(".git")).unwrap();
        fs::create_dir_all(dir.join("src")).unwrap();
        fs::write(dir.join("b.txt"), "").unwrap();
        fs::write(dir.join("A.txt"), "").unwrap();
        fs::write(dir.join("src/main.rs"), "").unwrap();

        let mut root = Node::new(&dir);
        let names: Vec<_> = root.children().iter().map(|n| n.name.clone()).collect();
        assert_eq!(names, ["src", "A.txt", "b.txt"]);
        assert_eq!(root.children()[0].children()[0].name, "main.rs");
        fs::remove_dir_all(&dir).unwrap();
    }
}
