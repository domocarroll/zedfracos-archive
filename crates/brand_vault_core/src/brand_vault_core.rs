//! brand_vault_core: GPUI-free parsing types for Obsidian vault notes.
//!
//! This crate contains the data types and parsing logic for reading
//! Obsidian markdown vaults. It has no dependency on GPUI or any UI
//! framework, making it usable from hearth-graph, CLI tools, or any
//! other consumer that needs vault data without the editor.

use anyhow::{Context as _, Result};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::Arc,
    time::SystemTime,
};
use walkdir::WalkDir;

// ── NoteId ──────────────────────────────────────────────────────────

#[derive(Debug, Clone, Hash, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoteId(Arc<str>);

impl NoteId {
    pub fn from_path(path: &Path, vault_root: &Path) -> Self {
        let relative = path.strip_prefix(vault_root).unwrap_or(path);
        let stem = relative.with_extension("");
        NoteId(stem.to_string_lossy().into())
    }

    pub fn new(id: impl Into<Arc<str>>) -> Self {
        NoteId(id.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for NoteId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

// ── MethodologyPhase ────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MethodologyPhase {
    Excavate,
    Architect,
    Calibrate,
    Rebel,
    Synthesize,
}

impl MethodologyPhase {
    pub fn display_name(&self) -> &'static str {
        match self {
            Self::Excavate => "EXCAVATE",
            Self::Architect => "ARCHITECT",
            Self::Calibrate => "CALIBRATE",
            Self::Rebel => "REBEL",
            Self::Synthesize => "SYNTHESIZE",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            Self::Excavate => "Discovery, truth-finding",
            Self::Architect => "Framework building",
            Self::Calibrate => "Culture alignment",
            Self::Rebel => "Identity, convention-breaking",
            Self::Synthesize => "Integration, delivery",
        }
    }
}

// ── Frontmatter ─────────────────────────────────────────────────────

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Frontmatter {
    pub title: Option<String>,
    pub project_id: Option<i64>,
    pub phase: Option<MethodologyPhase>,
    pub tags: Vec<String>,
    pub aliases: Vec<String>,
    #[serde(default)]
    pub custom: serde_json::Value,
}

impl Frontmatter {
    pub fn parse(yaml_content: &str) -> Self {
        let mut frontmatter = Frontmatter::default();

        if let Ok(value) =
            serde_json::from_str::<serde_json::Value>(&yaml_to_json_simple(yaml_content))
        {
            if let Some(obj) = value.as_object() {
                if let Some(title) = obj.get("title").and_then(|v| v.as_str()) {
                    frontmatter.title = Some(title.to_string());
                }
                if let Some(id) = obj.get("project_id").and_then(|v| v.as_i64()) {
                    frontmatter.project_id = Some(id);
                }
                if let Some(phase_str) = obj.get("phase").and_then(|v| v.as_str()) {
                    frontmatter.phase = match phase_str.to_lowercase().as_str() {
                        "excavate" => Some(MethodologyPhase::Excavate),
                        "architect" => Some(MethodologyPhase::Architect),
                        "calibrate" => Some(MethodologyPhase::Calibrate),
                        "rebel" => Some(MethodologyPhase::Rebel),
                        "synthesize" => Some(MethodologyPhase::Synthesize),
                        _ => None,
                    };
                }
                if let Some(tags) = obj.get("tags").and_then(|v| v.as_array()) {
                    frontmatter.tags = tags
                        .iter()
                        .filter_map(|v| v.as_str().map(String::from))
                        .collect();
                }
                if let Some(aliases) = obj.get("aliases").and_then(|v| v.as_array()) {
                    frontmatter.aliases = aliases
                        .iter()
                        .filter_map(|v| v.as_str().map(String::from))
                        .collect();
                }
                frontmatter.custom = value;
            }
        }

        frontmatter
    }
}

fn yaml_to_json_simple(yaml: &str) -> String {
    let mut json_obj = serde_json::Map::new();

    for line in yaml.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        if let Some((key, value)) = line.split_once(':') {
            let key = key.trim();
            let value = value.trim();

            if value.is_empty() {
                continue;
            }

            if value.starts_with('[') && value.ends_with(']') {
                let inner = &value[1..value.len() - 1];
                let items: Vec<serde_json::Value> = inner
                    .split(',')
                    .map(|s| serde_json::Value::String(s.trim().trim_matches('"').to_string()))
                    .collect();
                json_obj.insert(key.to_string(), serde_json::Value::Array(items));
            } else if value.starts_with('"') && value.ends_with('"') {
                json_obj.insert(
                    key.to_string(),
                    serde_json::Value::String(value[1..value.len() - 1].to_string()),
                );
            } else if let Ok(num) = value.parse::<i64>() {
                json_obj.insert(key.to_string(), serde_json::Value::Number(num.into()));
            } else if value == "true" {
                json_obj.insert(key.to_string(), serde_json::Value::Bool(true));
            } else if value == "false" {
                json_obj.insert(key.to_string(), serde_json::Value::Bool(false));
            } else {
                json_obj.insert(
                    key.to_string(),
                    serde_json::Value::String(value.to_string()),
                );
            }
        }
    }

    serde_json::to_string(&json_obj).unwrap_or_default()
}

// ── Note ────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct Note {
    pub id: NoteId,
    pub path: PathBuf,
    pub frontmatter: Frontmatter,
    pub content: String,
    pub outgoing_links: Vec<NoteId>,
    pub modified: SystemTime,
}

impl Note {
    pub fn display_title(&self) -> &str {
        self.frontmatter
            .title
            .as_deref()
            .unwrap_or_else(|| self.id.as_str())
    }

    pub fn parse(path: PathBuf, vault_root: &Path) -> Result<Self> {
        let content = std::fs::read_to_string(&path)
            .with_context(|| format!("Failed to read note: {}", path.display()))?;

        let modified = std::fs::metadata(&path)
            .and_then(|m| m.modified())
            .unwrap_or(SystemTime::UNIX_EPOCH);

        let id = NoteId::from_path(&path, vault_root);

        let (frontmatter, body) = extract_frontmatter(&content);
        let outgoing_links = extract_wikilinks(&body);

        Ok(Note {
            id,
            path,
            frontmatter,
            content: body,
            outgoing_links,
            modified,
        })
    }
}

// ── Parsing helpers ─────────────────────────────────────────────────

pub fn extract_frontmatter(content: &str) -> (Frontmatter, String) {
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

pub fn extract_wikilinks(content: &str) -> Vec<NoteId> {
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
                        links.push(NoteId(link_target.into()));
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

// ── LinkGraph ───────────────────────────────────────────────────────

pub struct LinkGraph {
    outgoing: HashMap<NoteId, Vec<NoteId>>,
    incoming: HashMap<NoteId, Vec<NoteId>>,
}

impl LinkGraph {
    pub fn new() -> Self {
        Self {
            outgoing: HashMap::new(),
            incoming: HashMap::new(),
        }
    }

    pub fn build(notes: &HashMap<NoteId, Note>) -> Self {
        let mut graph = Self::new();

        for (id, note) in notes {
            graph
                .outgoing
                .insert(id.clone(), note.outgoing_links.clone());

            for link in &note.outgoing_links {
                graph
                    .incoming
                    .entry(link.clone())
                    .or_default()
                    .push(id.clone());
            }
        }

        graph
    }

    pub fn backlinks(&self, id: &NoteId) -> &[NoteId] {
        self.incoming.get(id).map(|v| v.as_slice()).unwrap_or(&[])
    }

    pub fn forward_links(&self, id: &NoteId) -> &[NoteId] {
        self.outgoing.get(id).map(|v| v.as_slice()).unwrap_or(&[])
    }

    pub fn all_outgoing(&self) -> &HashMap<NoteId, Vec<NoteId>> {
        &self.outgoing
    }

    pub fn all_incoming(&self) -> &HashMap<NoteId, Vec<NoteId>> {
        &self.incoming
    }
}

impl Default for LinkGraph {
    fn default() -> Self {
        Self::new()
    }
}

// ── Vault Loading (filesystem, no GPUI) ─────────────────────────────

/// Load all markdown notes from a vault directory.
/// Returns a map of NoteId → Note. No GPUI dependency.
pub fn load_vault(vault_root: &Path) -> Result<HashMap<NoteId, Note>> {
    let mut notes_map = HashMap::new();

    for entry in WalkDir::new(vault_root)
        .follow_links(true)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        let entry_path = entry.path();

        // Skip hidden directories/files, but not the vault root itself
        if entry_path != vault_root
            && entry_path
                .file_name()
                .is_some_and(|name| name.to_string_lossy().starts_with('.'))
        {
            continue;
        }

        if entry_path.extension().is_some_and(|ext| ext == "md") {
            if let Ok(note) = Note::parse(entry_path.to_path_buf(), vault_root) {
                notes_map.insert(note.id.clone(), note);
            }
        }
    }

    Ok(notes_map)
}

// ── Tests ───────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn note_id_from_path() {
        let root = Path::new("/vault");
        let path = Path::new("/vault/notes/my-note.md");
        let id = NoteId::from_path(path, root);
        assert_eq!(id.as_str(), "notes/my-note");
    }

    #[test]
    fn note_id_display() {
        let id = NoteId::new("test-note");
        assert_eq!(id.to_string(), "test-note");
    }

    #[test]
    fn methodology_phase_display() {
        assert_eq!(MethodologyPhase::Excavate.display_name(), "EXCAVATE");
        assert_eq!(MethodologyPhase::Synthesize.display_name(), "SYNTHESIZE");
    }

    #[test]
    fn frontmatter_parse_basic() {
        let yaml = "title: My Note\nphase: excavate\ntags: [one, two]";
        let fm = Frontmatter::parse(yaml);
        assert_eq!(fm.title.as_deref(), Some("My Note"));
        assert_eq!(fm.phase, Some(MethodologyPhase::Excavate));
        assert_eq!(fm.tags, vec!["one", "two"]);
    }

    #[test]
    fn frontmatter_parse_empty() {
        let fm = Frontmatter::parse("");
        assert!(fm.title.is_none());
        assert!(fm.phase.is_none());
        assert!(fm.tags.is_empty());
    }

    #[test]
    fn extract_frontmatter_with_body() {
        let content = "---\ntitle: Hello\n---\nBody content here";
        let (fm, body) = extract_frontmatter(content);
        assert_eq!(fm.title.as_deref(), Some("Hello"));
        assert_eq!(body, "Body content here");
    }

    #[test]
    fn extract_frontmatter_no_frontmatter() {
        let content = "Just body content";
        let (fm, body) = extract_frontmatter(content);
        assert!(fm.title.is_none());
        assert_eq!(body, "Just body content");
    }

    #[test]
    fn extract_wikilinks_basic() {
        let content = "Link to [[note-one]] and [[note-two|alias]]";
        let links = extract_wikilinks(content);
        assert_eq!(links.len(), 2);
        assert_eq!(links[0].as_str(), "note-one");
        assert_eq!(links[1].as_str(), "note-two");
    }

    #[test]
    fn extract_wikilinks_with_heading() {
        let content = "See [[note#heading]]";
        let links = extract_wikilinks(content);
        assert_eq!(links.len(), 1);
        assert_eq!(links[0].as_str(), "note");
    }

    #[test]
    fn extract_wikilinks_empty() {
        let links = extract_wikilinks("No links here");
        assert!(links.is_empty());
    }

    #[test]
    fn link_graph_builds() {
        let mut notes = HashMap::new();
        let a = NoteId::new("a");
        let b = NoteId::new("b");

        notes.insert(
            a.clone(),
            Note {
                id: a.clone(),
                path: PathBuf::from("a.md"),
                frontmatter: Frontmatter::default(),
                content: String::new(),
                outgoing_links: vec![b.clone()],
                modified: SystemTime::UNIX_EPOCH,
            },
        );
        notes.insert(
            b.clone(),
            Note {
                id: b.clone(),
                path: PathBuf::from("b.md"),
                frontmatter: Frontmatter::default(),
                content: String::new(),
                outgoing_links: vec![],
                modified: SystemTime::UNIX_EPOCH,
            },
        );

        let graph = LinkGraph::build(&notes);
        assert_eq!(graph.forward_links(&a), &[b.clone()]);
        assert_eq!(graph.backlinks(&b), &[a.clone()]);
        assert!(graph.backlinks(&a).is_empty());
    }

    #[test]
    fn load_vault_from_tempdir() {
        let tmp = tempfile::tempdir().unwrap();
        let note_path = tmp.path().join("test-note.md");
        std::fs::write(
            &note_path,
            "---\ntitle: Test\nphase: architect\ntags: [rust]\n---\nBody of [[other-note]]",
        )
        .unwrap();

        let notes = load_vault(tmp.path()).unwrap();
        assert_eq!(notes.len(), 1);

        let note = notes.values().next().unwrap();
        assert_eq!(note.display_title(), "Test");
        assert_eq!(note.frontmatter.phase, Some(MethodologyPhase::Architect));
        assert_eq!(note.outgoing_links.len(), 1);
        assert_eq!(note.outgoing_links[0].as_str(), "other-note");
    }

    #[test]
    fn note_id_serde_roundtrip() {
        let id = NoteId::new("test/note");
        let json = serde_json::to_string(&id).unwrap();
        let back: NoteId = serde_json::from_str(&json).unwrap();
        assert_eq!(id, back);
    }
}
