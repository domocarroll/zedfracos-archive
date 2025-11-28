use anyhow::Result;
use brand_vault::{MethodologyPhase, Note, NoteId, Vault, VaultEvent};
use editor::{Editor, EditorElement, EditorStyle};
use gpui::{
    actions, px, relative, rems, Action, App, AsyncWindowContext, ClickEvent, Context, Entity,
    EventEmitter, FocusHandle, Focusable, InteractiveElement, IntoElement, ParentElement, Pixels,
    Render, SharedString, Styled, Subscription, TextStyle, UniformListScrollHandle, WeakEntity,
    Window, uniform_list,
};
use menu::{Confirm, SelectNext, SelectPrevious};
use schemars::JsonSchema;
use serde::Deserialize;
use settings::Settings;
use std::ops::Range;
use theme::ThemeSettings;
use ui::{
    h_flex, v_flex, Color, Icon, IconName, IconSize, Label, LabelCommon, LabelSize, ListItem,
    ListItemSpacing, Toggleable, prelude::*,
};
use workspace::{
    OpenOptions, Workspace,
    dock::{DockPosition, Panel, PanelEvent},
};

const BRAND_VAULT_PANEL_KEY: &str = "BrandVaultPanel";

actions!(brand_vault_panel, [ToggleFocus]);

#[derive(PartialEq, Clone, Deserialize, Default, JsonSchema, Action)]
#[action(namespace = brand_vault_panel)]
#[serde(deny_unknown_fields)]
pub struct OpenNoteByIndex {
    pub index: usize,
}

pub fn init(cx: &mut App) {
    cx.observe_new(|workspace: &mut Workspace, _, _| {
        workspace.register_action(|workspace, _: &ToggleFocus, window, cx| {
            workspace.toggle_panel_focus::<BrandVaultPanel>(window, cx);
        });
    })
    .detach();
}

pub struct BrandVaultPanel {
    vault: Option<Entity<Vault>>,
    query_editor: Entity<Editor>,
    focus_handle: FocusHandle,
    scroll_handle: UniformListScrollHandle,
    workspace: WeakEntity<Workspace>,
    width: Option<Pixels>,
    selected_note: Option<NoteId>,
    visible_notes: Vec<Note>,
    filter_phase: Option<MethodologyPhase>,
    search_query: String,
    _subscriptions: Vec<Subscription>,
}

impl BrandVaultPanel {
    pub fn new(workspace: &mut Workspace, window: &mut Window, cx: &mut Context<Workspace>) -> Entity<Self> {
        let vault_path = dirs::home_dir()
            .map(|home| home.join("Documents/subfrac.os"))
            .filter(|p| p.exists());

        cx.new(|cx| {
            let focus_handle = cx.focus_handle();
            let mut subscriptions = Vec::new();

            let vault = vault_path.map(|path| {
                let vault = cx.new(|cx| Vault::new(path, cx));
                subscriptions.push(cx.subscribe(&vault, Self::on_vault_event));
                vault
            });

            let query_editor = cx.new(|cx| {
                let mut input = Editor::single_line(window, cx);
                input.set_placeholder_text("Search notes...", window, cx);
                input
            });
            subscriptions.push(cx.subscribe(&query_editor, Self::on_query_change));

            let mut panel = Self {
                vault,
                query_editor,
                focus_handle,
                scroll_handle: UniformListScrollHandle::new(),
                workspace: workspace.weak_handle(),
                width: None,
                selected_note: None,
                visible_notes: Vec::new(),
                filter_phase: None,
                search_query: String::new(),
                _subscriptions: subscriptions,
            };

            panel.update_visible_notes(cx);
            panel
        })
    }

    pub async fn load(
        workspace: WeakEntity<Workspace>,
        mut cx: AsyncWindowContext,
    ) -> Result<Entity<Self>> {
        workspace.update_in(&mut cx, |workspace, window, cx| {
            BrandVaultPanel::new(workspace, window, cx)
        })
    }

    fn on_vault_event(
        &mut self,
        _vault: Entity<Vault>,
        event: &VaultEvent,
        cx: &mut Context<Self>,
    ) {
        match event {
            VaultEvent::Loaded => {
                self.update_visible_notes(cx);
                cx.notify();
            }
            VaultEvent::NoteChanged(_) | VaultEvent::NoteAdded(_) | VaultEvent::NoteRemoved(_) => {
                self.update_visible_notes(cx);
                cx.notify();
            }
        }
    }

    fn update_visible_notes(&mut self, cx: &mut Context<Self>) {
        let Some(vault) = &self.vault else {
            self.visible_notes.clear();
            return;
        };

        let vault = vault.read(cx);

        let mut notes = if let Some(phase) = self.filter_phase {
            vault.notes_by_phase(phase)
        } else if !self.search_query.is_empty() {
            vault.search(&self.search_query)
        } else {
            vault.notes()
        };

        notes.sort_by(|a, b| a.display_title().cmp(b.display_title()));
        self.visible_notes = notes;
    }

    fn select_next(&mut self, _: &SelectNext, _window: &mut Window, cx: &mut Context<Self>) {
        if self.visible_notes.is_empty() {
            return;
        }

        let current_idx = self.selected_note.as_ref().and_then(|selected| {
            self.visible_notes
                .iter()
                .position(|n| &n.id == selected)
        });

        let next_idx = match current_idx {
            Some(idx) => (idx + 1).min(self.visible_notes.len() - 1),
            None => 0,
        };

        self.selected_note = self.visible_notes.get(next_idx).map(|n| n.id.clone());
        cx.notify();
    }

    fn select_previous(&mut self, _: &SelectPrevious, _window: &mut Window, cx: &mut Context<Self>) {
        if self.visible_notes.is_empty() {
            return;
        }

        let current_idx = self.selected_note.as_ref().and_then(|selected| {
            self.visible_notes
                .iter()
                .position(|n| &n.id == selected)
        });

        let prev_idx = match current_idx {
            Some(idx) => idx.saturating_sub(1),
            None => 0,
        };

        self.selected_note = self.visible_notes.get(prev_idx).map(|n| n.id.clone());
        cx.notify();
    }

    fn confirm(&mut self, _: &Confirm, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(note_id) = self.selected_note.clone() {
            self.open_note(&note_id, window, cx);
        }
    }

    fn open_note_by_index(
        &mut self,
        action: &OpenNoteByIndex,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(note) = self.visible_notes.get(action.index) {
            let note_id = note.id.clone();
            self.selected_note = Some(note_id.clone());
            self.open_note(&note_id, window, cx);
            cx.notify();
        }
    }

    fn open_note(&mut self, note_id: &NoteId, window: &mut Window, cx: &mut Context<Self>) {
        let Some(vault) = &self.vault else { return };
        let Some(note) = vault.read(cx).get_note(note_id) else { return };

        if let Some(workspace) = self.workspace.upgrade() {
            workspace.update(cx, |workspace, cx| {
                let path = note.path.clone();
                let options = OpenOptions {
                    focus: Some(true),
                    ..Default::default()
                };
                workspace
                    .open_abs_path(path, options, window, cx)
                    .detach();
            });
        }
    }

    fn render_empty_state(&self, cx: &App) -> impl IntoElement {
        let vault_exists = self.vault.is_some();
        let is_loading = self.vault.as_ref().map(|v| v.read(cx).is_loading()).unwrap_or(false);

        v_flex()
            .size_full()
            .justify_center()
            .items_center()
            .gap_2()
            .child(
                Icon::new(IconName::Book)
                    .size(IconSize::Medium)
                    .color(Color::Muted)
            )
            .child(
                Label::new(if !vault_exists {
                    "No vault found at ~/Documents/subfrac.os"
                } else if is_loading {
                    "Loading vault..."
                } else {
                    "No notes found"
                })
                .size(LabelSize::Small)
                .color(Color::Muted)
            )
    }

    fn render_header(&self, cx: &App) -> impl IntoElement {
        let note_count = self.visible_notes.len();
        let total_count = self.vault.as_ref()
            .map(|v| v.read(cx).note_count())
            .unwrap_or(0);

        let count_text = if note_count == total_count {
            format!("{} notes", total_count)
        } else {
            format!("{}/{}", note_count, total_count)
        };

        h_flex()
            .w_full()
            .px_2()
            .py_1()
            .border_b_1()
            .border_color(cx.theme().colors().border)
            .justify_between()
            .items_center()
            .child(
                Label::new("Brand Vault")
                    .size(LabelSize::Small)
                    .color(Color::Default)
            )
            .child(
                Label::new(count_text)
                    .size(LabelSize::XSmall)
                    .color(Color::Muted)
            )
    }

    fn on_query_change(
        &mut self,
        _: Entity<Editor>,
        event: &editor::EditorEvent,
        cx: &mut Context<Self>,
    ) {
        if let editor::EditorEvent::Edited { .. } = event {
            self.search_query = self.query_editor.read(cx).text(cx).to_string();
            self.update_visible_notes(cx);
            self.scroll_handle.scroll_to_item(0, gpui::ScrollStrategy::Top);
            cx.notify();
        }
    }

    fn render_search(&self, cx: &mut Context<Self>) -> impl IntoElement {
        h_flex()
            .w_full()
            .h_7()
            .px_2()
            .py_1()
            .gap_2()
            .border_b_1()
            .border_color(cx.theme().colors().border)
            .child(Icon::new(IconName::MagnifyingGlass).color(Color::Muted).size(IconSize::Small))
            .child(self.render_text_input(&self.query_editor, cx))
    }

    fn render_text_input(
        &self,
        editor: &Entity<Editor>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let settings = ThemeSettings::get_global(cx);
        let text_style = TextStyle {
            color: cx.theme().colors().text,
            font_family: settings.ui_font.family.clone(),
            font_features: settings.ui_font.features.clone(),
            font_fallbacks: settings.ui_font.fallbacks.clone(),
            font_size: rems(0.8125).into(),
            font_weight: settings.ui_font.weight,
            line_height: relative(1.3),
            ..Default::default()
        };

        EditorElement::new(
            editor,
            EditorStyle {
                background: cx.theme().colors().panel_background,
                local_player: cx.theme().players().local(),
                text: text_style,
                ..Default::default()
            },
        )
    }
}

impl EventEmitter<PanelEvent> for BrandVaultPanel {}

impl Panel for BrandVaultPanel {
    fn position(&self, _window: &Window, _cx: &App) -> DockPosition {
        DockPosition::Left
    }

    fn position_is_valid(&self, position: DockPosition) -> bool {
        matches!(position, DockPosition::Left | DockPosition::Right)
    }

    fn set_position(&mut self, _position: DockPosition, _window: &mut Window, _cx: &mut Context<Self>) {
    }

    fn size(&self, _window: &Window, _cx: &App) -> Pixels {
        self.width.unwrap_or(px(240.))
    }

    fn set_size(&mut self, size: Option<Pixels>, _window: &mut Window, cx: &mut Context<Self>) {
        self.width = size;
        cx.notify();
    }

    fn icon(&self, _window: &Window, _cx: &App) -> Option<IconName> {
        Some(IconName::Book)
    }

    fn icon_tooltip(&self, _window: &Window, _cx: &App) -> Option<&'static str> {
        Some("Brand Vault")
    }

    fn toggle_action(&self) -> Box<dyn Action> {
        Box::new(ToggleFocus)
    }

    fn persistent_name() -> &'static str {
        "Brand Vault Panel"
    }

    fn panel_key() -> &'static str {
        BRAND_VAULT_PANEL_KEY
    }

    fn starts_open(&self, _window: &Window, _cx: &App) -> bool {
        false
    }

    fn activation_priority(&self) -> u32 {
        2
    }
}

impl Focusable for BrandVaultPanel {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for BrandVaultPanel {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let has_notes = !self.visible_notes.is_empty();
        let has_vault = self.vault.is_some();
        let notes = self.visible_notes.clone();
        let selected = self.selected_note.clone();

        v_flex()
            .id("brand-vault-panel")
            .size_full()
            .bg(cx.theme().colors().panel_background)
            .track_focus(&self.focus_handle(cx))
            .on_action(cx.listener(Self::select_next))
            .on_action(cx.listener(Self::select_previous))
            .on_action(cx.listener(Self::confirm))
            .on_action(cx.listener(Self::open_note_by_index))
            .child(self.render_header(cx))
            .when(has_vault, |this| this.child(self.render_search(cx)))
            .when(!has_notes, |this| {
                this.child(self.render_empty_state(cx))
            })
            .when(has_notes, |this| {
                let note_count = notes.len();
                this.child(
                    uniform_list(
                        "notes-list",
                        note_count,
                        {
                            let notes = notes.clone();
                            let selected = selected.clone();
                            move |range: Range<usize>, _window, _cx| {
                                range
                                    .map(|ix| {
                                        let note = &notes[ix];
                                        let is_selected = selected.as_ref() == Some(&note.id);
                                        let title: SharedString = note.display_title().to_string().into();

                                        let phase_icon = note.frontmatter.phase.map(|phase| {
                                            let (icon, color) = match phase {
                                                MethodologyPhase::Excavate => (IconName::MagnifyingGlass, Color::Warning),
                                                MethodologyPhase::Architect => (IconName::Folder, Color::Accent),
                                                MethodologyPhase::Calibrate => (IconName::Settings, Color::Success),
                                                MethodologyPhase::Rebel => (IconName::Flame, Color::Error),
                                                MethodologyPhase::Synthesize => (IconName::Sparkle, Color::Created),
                                            };
                                            Icon::new(icon).color(color).size(IconSize::Small)
                                        });

                                        ListItem::new(ix)
                                            .toggle_state(is_selected)
                                            .inset(true)
                                            .spacing(ListItemSpacing::Sparse)
                                            .on_click(move |_event: &ClickEvent, window, cx| {
                                                window.dispatch_action(
                                                    Box::new(OpenNoteByIndex { index: ix }),
                                                    cx,
                                                );
                                            })
                                            .child(
                                                h_flex()
                                                    .gap_2()
                                                    .items_center()
                                                    .when_some(phase_icon, |this, icon| this.child(icon))
                                                    .child(
                                                        Label::new(title)
                                                            .size(LabelSize::Small)
                                                            .color(if is_selected { Color::Default } else { Color::Muted })
                                                    )
                                            )
                                    })
                                    .collect()
                            }
                        },
                    )
                    .flex_1()
                    .with_sizing_behavior(gpui::ListSizingBehavior::Infer)
                    .track_scroll(self.scroll_handle.clone())
                )
            })
    }
}
