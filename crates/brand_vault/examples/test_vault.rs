use std::path::PathBuf;

fn main() {
    let vault_path = PathBuf::from(std::env::var("HOME").unwrap())
        .join("Documents/subfrac.os");

    println!("Testing Brand Vault at: {}", vault_path.display());
    println!("=====================================\n");

    if !vault_path.exists() {
        println!("ERROR: Vault path does not exist!");
        return;
    }

    let mut notes_found = 0;
    let mut notes_with_frontmatter = 0;
    let mut notes_with_links = 0;
    let mut total_links = 0;

    for entry in walkdir::WalkDir::new(&vault_path)
        .follow_links(true)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        let path = entry.path();

        if path.components().any(|c| c.as_os_str().to_string_lossy().starts_with('.')) {
            continue;
        }

        if path.extension().map_or(false, |ext| ext == "md") {
            notes_found += 1;

            if let Ok(content) = std::fs::read_to_string(path) {
                let (frontmatter, body) = extract_frontmatter(&content);

                if frontmatter.title.is_some() || !frontmatter.tags.is_empty() {
                    notes_with_frontmatter += 1;
                }

                let links = extract_wikilinks(&body);
                if !links.is_empty() {
                    notes_with_links += 1;
                    total_links += links.len();
                }
            }
        }
    }

    println!("RESULTS:");
    println!("--------");
    println!("Total markdown files: {}", notes_found);
    println!("Notes with frontmatter: {}", notes_with_frontmatter);
    println!("Notes with wikilinks: {}", notes_with_links);
    println!("Total wikilinks found: {}", total_links);
    println!("\nVault parsing successful!");
}

fn extract_frontmatter(content: &str) -> (Frontmatter, String) {
    let content = content.trim();

    if !content.starts_with("---") {
        return (Frontmatter::default(), content.to_string());
    }

    let rest = &content[3..];
    if let Some(end_idx) = rest.find("\n---") {
        let yaml = &rest[..end_idx];
        let body = &rest[end_idx + 4..];
        (Frontmatter::parse(yaml), body.trim().to_string())
    } else {
        (Frontmatter::default(), content.to_string())
    }
}

fn extract_wikilinks(content: &str) -> Vec<String> {
    let mut links = Vec::new();
    let mut i = 0;
    let bytes = content.as_bytes();

    while i < bytes.len().saturating_sub(1) {
        if bytes[i] == b'[' && bytes[i + 1] == b'[' {
            i += 2;
            let start = i;

            while i < bytes.len().saturating_sub(1) {
                if bytes[i] == b']' && bytes[i + 1] == b']' {
                    let link_text = &content[start..i];
                    let link_target = link_text
                        .split('|')
                        .next()
                        .unwrap_or(link_text)
                        .split('#')
                        .next()
                        .unwrap_or(link_text)
                        .trim();

                    if !link_target.is_empty() {
                        links.push(link_target.to_string());
                    }
                    i += 2;
                    break;
                }
                i += 1;
            }
        } else {
            i += 1;
        }
    }

    links
}

#[derive(Default)]
struct Frontmatter {
    title: Option<String>,
    tags: Vec<String>,
}

impl Frontmatter {
    fn parse(yaml: &str) -> Self {
        let mut frontmatter = Frontmatter::default();

        for line in yaml.lines() {
            let line = line.trim();
            if let Some((key, value)) = line.split_once(':') {
                let key = key.trim();
                let value = value.trim();

                if key == "title" && !value.is_empty() {
                    frontmatter.title = Some(value.trim_matches('"').to_string());
                }
                if key == "tags" && value.starts_with('[') {
                    let inner = value.trim_start_matches('[').trim_end_matches(']');
                    frontmatter.tags = inner
                        .split(',')
                        .map(|s| s.trim().trim_matches('"').to_string())
                        .filter(|s| !s.is_empty())
                        .collect();
                }
            }
        }

        frontmatter
    }
}
