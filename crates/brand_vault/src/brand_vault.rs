mod vault_settings;

use collections::HashMap;
use gpui::{App, AppContext as _, Context, EventEmitter};
use parking_lot::RwLock;
use std::{path::PathBuf, sync::Arc};
use util::ResultExt;

// Re-export all core types so existing consumers don't break
pub use brand_vault_core::{
    extract_frontmatter, extract_wikilinks, load_vault, Frontmatter, LinkGraph, MethodologyPhase,
    Note, NoteId,
};
pub use vault_settings::BrandVaultSettings;

pub fn init(cx: &mut App) {
    BrandVaultSettings::register(cx);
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
                    let std_notes = load_vault(&path).unwrap_or_default();
                    let link_graph = LinkGraph::build(&std_notes);
                    let notes_map: HashMap<NoteId, Note> = std_notes.into_iter().collect();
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
