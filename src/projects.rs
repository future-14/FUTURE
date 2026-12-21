//! Only folder titles, inferred stack labels and curated catalog text are public.
use serde::Deserialize;
use std::{
    collections::HashSet,
    error::Error,
    fs,
    path::Path,
    time::{Duration, Instant},
};

pub(crate) struct Feed(tokio::sync::Mutex<(Instant, String)>);

impl Feed {
    pub fn new() -> Result<Self, Box<dyn Error>> {
        Ok(Self(tokio::sync::Mutex::new((
            Instant::now(),
            load(Path::new("projects"))?,
        ))))
    }

    pub async fn cards(&self) -> String {
        let mut state = self.0.lock().await;
        if state.0.elapsed() >= Duration::from_secs(1) {
            if let Ok(Some(cards)) =
                tokio::task::spawn_blocking(|| load(Path::new("projects")).ok()).await
            {
                state.1 = cards;
            }
            state.0 = Instant::now();
        }
        state.1.clone()
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Project {
    id: String,
    name: String,
    label: String,
    description: String,
}

fn stack(folder: &Path) -> String {
    let mut tags = std::collections::BTreeSet::new();
    for file in fs::read_dir(folder).into_iter().flatten().flatten() {
        if !file.file_type().is_ok_and(|t| t.is_file()) {
            continue;
        }
        let name = file.file_name().to_string_lossy().to_lowercase();
        tags.insert(match name.as_str() {
            "cargo.toml" => "Rust",
            "package.json" => "Node.js",
            "pyproject.toml" | "requirements.txt" => "Python",
            _ => match name.rsplit_once('.').map(|(_, ext)| ext) {
                Some("html") => "HTML",
                Some("css") => "CSS",
                Some("js") => "JavaScript",
                Some("ts") => "TypeScript",
                Some("rs") => "Rust",
                Some("php") => "PHP",
                Some("py") => "Python",
                _ => continue,
            },
        });
    }
    if tags.is_empty() {
        return "Project".into();
    }
    tags.into_iter().collect::<Vec<_>>().join(" · ")
}

fn load(root: &Path) -> Result<String, Box<dyn Error>> {
    let mut projects: Vec<Project> =
        serde_json::from_str(&fs::read_to_string(root.join("catalog.json"))?)?;
    let mut folders = Vec::new();
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let meta = entry.metadata()?;
        if !meta.is_dir() || meta.is_symlink() {
            continue;
        }
        #[cfg(windows)]
        if std::os::windows::fs::MetadataExt::file_attributes(&meta) & 0x402 != 0 {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        let key = name.to_lowercase();
        if name.starts_with(['.', '_'])
            || matches!(
                key.as_str(),
                "target" | "node_modules" | "dist" | "build" | "vendor" | "desktop.ini"
            )
            || projects.iter().any(|p| p.id == key)
        {
            continue;
        }
        let title = name
            .split(['-', '_', ' '])
            .filter(|w| !w.is_empty())
            .map(|w| {
                let mut chars = w.chars();
                format!("{}{}", chars.next().unwrap().to_uppercase(), chars.as_str())
            })
            .collect::<Vec<_>>()
            .join(" ");
        if !title.is_empty() {
            folders.push((key, title, entry.path()));
        }
    }
    folders.sort();
    let pinned = projects.len();
    for (i, (_, name, path)) in folders.into_iter().enumerate() {
        projects.push(Project {
            id: format!("folder_{i}"),
            name,
            label: stack(&path),
            description: String::new(),
        });
    }
    render(projects, pinned)
}

// User-editable strings only occur inside HTML text nodes.
fn text(s: &str) -> String {
    s.trim()
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn render(projects: Vec<Project>, pinned: usize) -> Result<String, Box<dyn Error>> {
    let mut ids = HashSet::new();
    let mut cards = String::new();

    for (index, project) in projects.into_iter().enumerate() {
        let id = project.id;
        if index < pinned {
            if id.is_empty()
                || !id
                    .bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
                || !ids.insert(id.clone())
            {
                return Err(
                    "Project IDs must be unique and use lowercase letters, digits or hyphens"
                        .into(),
                );
            }
            if [&project.name, &project.label, &project.description]
                .iter()
                .any(|v| v.trim().is_empty())
            {
                return Err(format!("Missing project details for {id}").into());
            }
        }
        let (layout, action, preview) = match id.as_str() {
            "nodeeye" => (
                "",
                r#"<button class="demo-btn" type="button" aria-controls="nodeeye-demo" aria-haspopup="dialog">Try demo</button>"#,
                include_str!("../templates/nodeeye.html"),
            ),
            _ => (" text-only", "", ""),
        };
        cards.push_str(&format!(
            include_str!("../templates/project.html"),
            id = id,
            layout = layout,
            name = text(&project.name),
            label = text(&project.label),
            description = text(&project.description),
            action = action,
            preview = preview
        ));
    }
    if cards.is_empty() {
        cards.push_str("<p>No projects to show yet.</p>");
    }
    Ok(cards)
}

#[cfg(test)]
mod tests {
    fn render(input: &str) -> Result<String, Box<dyn std::error::Error>> {
        let rows: Vec<super::Project> = serde_json::from_str(input)?;
        let count = rows.len();
        super::render(rows, count)
    }
    use serde_json::json;

    #[test]
    fn catalog_preserves_order_escapes_text_and_limits_demo_to_nodeeye() {
        let rows = json!([
            {"id":"utility","name":"A & B","label":"Rust","description":"Use <sample>"},
            {"id":"nodeeye","name":"NodeEye","label":"Monitoring","description":"Sample endpoint"}
        ]);
        let html = render(&rows.to_string()).unwrap();
        assert!(html.find("A &amp; B").unwrap() < html.find("NodeEye").unwrap());
        assert!(html.contains("Use &lt;sample&gt;"));
        assert_eq!(html.matches("<article ").count(), 2);
        assert_eq!(html.matches("Try demo").count(), 1);
    }

    #[test]
    fn directory_changes_only_publish_titles_and_stack() {
        use std::fs;
        let root = std::env::temp_dir().join(format!("archive-test-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        fs::write(
            root.join("catalog.json"),
            r#"[{"id":"nodeeye","name":"NodeEye","label":"Rust","description":"Demo"}]"#,
        )
        .unwrap();
        for dir in [
            "NodeEye",
            "_private",
            ".hidden",
            "node_modules",
            "green-&-blue",
        ] {
            fs::create_dir(root.join(dir)).unwrap();
        }
        let path = root.join("green-&-blue");
        fs::write(path.join("Cargo.toml"), "private-data").unwrap();
        fs::write(path.join("README.md"), "private-data").unwrap();
        let page = super::load(&root).unwrap();
        assert_eq!(page.matches("<article ").count(), 2);
        assert!(page.contains("Green &amp; Blue") && !page.contains("private-data"));
        assert_eq!(page.matches(">Rust</p>").count(), 2);
        fs::rename(path, root.join("updated")).unwrap();
        assert!(super::load(&root).unwrap().contains(">Updated</h3>"));
        fs::remove_dir_all(root.join("updated")).unwrap();
        assert_eq!(super::load(&root).unwrap().matches("<article ").count(), 1);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn invalid_or_duplicate_ids_are_rejected() {
        let item = json!({"id":"test", "name":"Test", "description":"Description", "label":"Rust"});
        assert!(render(&json!([item, item]).to_string()).is_err());
        let mut bad = item;
        bad["id"] = json!("invalid id");
        assert!(render(&json!([bad]).to_string()).is_err());
    }
}
