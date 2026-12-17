//! Only the catalog is public content. Project directories are never read.
use serde::Deserialize;
use std::{collections::HashSet, error::Error, fs};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Project {
    id: String,
    name: String,
    label: String,
    description: String,
}

pub(crate) fn load() -> Result<String, Box<dyn Error>> {
    render(&fs::read_to_string("projects/catalog.json")?)
}

// User-editable strings only occur inside HTML text nodes.
fn text(s: &str) -> String {
    s.trim()
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn render(input: &str) -> Result<String, Box<dyn Error>> {
    let projects: Vec<Project> = serde_json::from_str(input)?;
    let mut ids = HashSet::new();
    let mut cards = String::new();

    for project in projects {
        let id = project.id;
        if id.is_empty()
            || !id
                .bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
            || !ids.insert(id.clone())
        {
            return Err(
                "Project IDs must be unique and use lowercase letters, digits or hyphens".into(),
            );
        }
        if [&project.name, &project.label, &project.description]
            .iter()
            .any(|v| v.trim().is_empty())
        {
            return Err(format!("Missing project details for {id}").into());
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
    use super::render;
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
    fn invalid_or_duplicate_ids_are_rejected() {
        let item = json!({"id":"test", "name":"Test", "description":"Description", "label":"Rust"});
        assert!(render(&json!([item, item]).to_string()).is_err());
        let mut bad = item;
        bad["id"] = json!("invalid id");
        assert!(render(&json!([bad]).to_string()).is_err());
    }
}
