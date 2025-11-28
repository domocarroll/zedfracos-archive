mod vault_settings;

use anyhow::{Context as _, Result};
use collections::HashMap;
use gpui::{App, AppContext as _, Context, EventEmitter};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::SystemTime,
};
use util::ResultExt;
use walkdir::WalkDir;

pub use vault_settings::BrandVaultSettings;

pub fn init(cx: &mut App) {
    BrandVaultSettings::register(cx);
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct NoteId(Arc<str>);

impl NoteId {
    pub fn from_path(path: &Path, vault_root: &Path) -> Self {
        let relative = path.strip_prefix(vault_root).unwrap_or(path);
        let stem = relative.with_extension("");
        NoteId(stem.to_string_lossy().into())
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

#[derive(Debug, Clone, Default)]
pub struct Frontmatter {
    pub title: Option<String>,
    pub project_id: Option<i64>,
    pub phase: Option<MethodologyPhase>,
    pub tags: Vec<String>,
    pub aliases: Vec<String>,
    pub custom: serde_json::Value,
}

impl Frontmatter {
    fn parse(yaml_content: &str) -> Self {
        let mut frontmatter = Frontmatter::default();

        if let Ok(value) = serde_json::from_str::<serde_json::Value>(
            &yaml_to_json_simple(yaml_content),
        ) {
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
                json_obj.insert(key.to_string(), serde_json::Value::String(value.to_string()));
            }
        }
    }

    serde_json::to_string(&json_obj).unwrap_or_default()
}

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

    fn parse(path: PathBuf, vault_root: &Path) -> Result<Self> {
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

fn extract_wikilinks(content: &str) -> Vec<NoteId> {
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

pub struct LinkGraph {
    outgoing: HashMap<NoteId, Vec<NoteId>>,
    incoming: HashMap<NoteId, Vec<NoteId>>,
}

impl LinkGraph {
    pub fn new() -> Self {
        Self {
            outgoing: HashMap::default(),
            incoming: HashMap::default(),
        }
    }

    pub fn build(notes: &HashMap<NoteId, Note>) -> Self {
        let mut graph = Self::new();

        for (id, note) in notes {
            graph.outgoing.insert(id.clone(), note.outgoing_links.clone());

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
}

impl Default for LinkGraph {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub enum VaultEvent {
    Loaded,
    NoteChanged(NoteId),
    NoteAdded(NoteId),
    NoteRemoved(NoteId),
}

pub struct Vault {
    pub path: PathBuf,
    notes: Arc<RwLock<HashMap<NoteId, Note>>>,
    links: Arc<RwLock<LinkGraph>>,
    loading: bool,
}

impl EventEmitter<VaultEvent> for Vault {}

impl Vault {
    pub fn new(path: PathBuf, cx: &mut Context<Self>) -> Self {
        let notes = Arc::new(RwLock::new(HashMap::default()));
        let links = Arc::new(RwLock::new(LinkGraph::new()));

        let mut vault = Self {
            path,
            notes,
            links,
            loading: true,
        };

        vault.load(cx);

        vault
    }

    pub fn is_loading(&self) -> bool {
        self.loading
    }

    fn load(&mut self, cx: &mut Context<Self>) {
        let path = self.path.clone();
        let notes_clone = self.notes.clone();
        let links_clone = self.links.clone();

        cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    let mut notes_map = HashMap::default();

                    for entry in WalkDir::new(&path)
                        .follow_links(true)
                        .into_iter()
                        .filter_map(|e| e.ok())
                    {
                        let entry_path = entry.path();

                        if entry_path
                            .components()
                            .any(|c| c.as_os_str().to_string_lossy().starts_with('.'))
                        {
                            continue;
                        }

                        if entry_path.extension().map_or(false, |ext| ext == "md") {
                            if let Ok(note) = Note::parse(entry_path.to_path_buf(), &path) {
                                notes_map.insert(note.id.clone(), note);
                            }
                        }
                    }

                    let link_graph = LinkGraph::build(&notes_map);

                    (notes_map, link_graph)
                })
                .await;

            let (notes_map, link_graph) = result;

            *notes_clone.write() = notes_map;
            *links_clone.write() = link_graph;

            this.update(cx, |vault, cx| {
                vault.loading = false;
                cx.emit(VaultEvent::Loaded);
                cx.notify();
            })
            .log_err();
        })
        .detach();
    }

    pub fn reload(&mut self, cx: &mut Context<Self>) {
        self.loading = true;
        cx.notify();
        self.load(cx);
    }

    pub fn notes(&self) -> Vec<Note> {
        self.notes.read().values().cloned().collect()
    }

    pub fn note_count(&self) -> usize {
        self.notes.read().len()
    }

    pub fn get_note(&self, id: &NoteId) -> Option<Note> {
        self.notes.read().get(id).cloned()
    }

    pub fn get_note_by_title(&self, title: &str) -> Option<Note> {
        let title_lower = title.to_lowercase();
        self.notes.read().values().find(|note| {
            note.display_title().to_lowercase() == title_lower
                || note.id.as_str().to_lowercase() == title_lower
        }).cloned()
    }

    pub fn backlinks(&self, id: &NoteId) -> Vec<NoteId> {
        self.links.read().backlinks(id).to_vec()
    }

    pub fn search(&self, query: &str) -> Vec<Note> {
        let query_lower = query.to_lowercase();
        let notes = self.notes.read();

        notes
            .values()
            .filter(|note| {
                note.display_title().to_lowercase().contains(&query_lower)
                    || note.content.to_lowercase().contains(&query_lower)
                    || note.frontmatter.tags.iter().any(|t| t.to_lowercase().contains(&query_lower))
            })
            .cloned()
            .collect()
    }

    pub fn notes_by_phase(&self, phase: MethodologyPhase) -> Vec<Note> {
        let notes = self.notes.read();
        notes
            .values()
            .filter(|note| note.frontmatter.phase == Some(phase))
            .cloned()
            .collect()
    }

    pub fn recent_notes(&self, limit: usize) -> Vec<Note> {
        let notes = self.notes.read();
        let mut sorted: Vec<_> = notes.values().cloned().collect();
        sorted.sort_by(|a, b| b.modified.cmp(&a.modified));
        sorted.truncate(limit);
        sorted
    }

    pub fn notes_with_tag(&self, tag: &str) -> Vec<Note> {
        let tag_lower = tag.to_lowercase();
        let notes = self.notes.read();
        notes
            .values()
            .filter(|note| {
                note.frontmatter
                    .tags
                    .iter()
                    .any(|t| t.to_lowercase() == tag_lower)
            })
            .cloned()
            .collect()
    }

    pub fn all_tags(&self) -> Vec<String> {
        let notes = self.notes.read();
        let mut tags: Vec<String> = notes
            .values()
            .flat_map(|note| note.frontmatter.tags.iter().cloned())
            .collect();
        tags.sort();
        tags.dedup();
        tags
    }
}
