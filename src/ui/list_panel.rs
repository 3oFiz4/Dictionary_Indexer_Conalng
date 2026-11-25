use crate::models::{CollisionReport, Dictionary};
use crate::ui::keybinds::{ActiveArea, VimMode, VimNavState};
use crate::ui::theme;
use crate::ui::tooltips::{label_with_tooltip, LIST_POS_FILTER, LIST_SEARCH};
use eframe::egui;

pub const POS_FILTER_OPTIONS: &[&str] = &[
    "all",
    "noun",
    "verb",
    "particle",
    "classifier",
    "modifier",
    "adverb",
    "pronoun",
    "demonstrative",
    "interrogative",
    "other",
];

/// Actions emitted by `LexiconListPanel` to the application controller.
pub enum ListAction {
    None,
    Select(usize),
    CreateNew,
    Delete(usize),
}

/// Left sidebar: search, POS filter, and selectable vocabulary list.
pub struct LexiconListPanel {
    pub search_query: String,
    pub pos_filter: String,
    pub collisions_only: bool,
    pub scroll_to_selected: bool,
    // Cached filtered indices to avoid O(N) string scanning every frame
    cached_indices: Vec<usize>,
    cached_revision: u64,
    cached_query: String,
    cached_pos: String,
    cached_collisions_only: bool,
    cache_valid: bool,
}

impl Default for LexiconListPanel {
    fn default() -> Self {
        Self {
            search_query: String::new(),
            pos_filter: "all".to_string(),
            collisions_only: false,
            scroll_to_selected: false,
            cached_indices: Vec::new(),
            cached_revision: 0,
            cached_query: String::new(),
            cached_pos: String::new(),
            cached_collisions_only: false,
            cache_valid: false,
        }
    }
}

impl LexiconListPanel {
    /// Returns cached filtered indices, recomputing only when inputs or lexicon revision change.
    pub fn filtered_indices(
        &mut self,
        dict: &Dictionary,
        collisions: &CollisionReport,
        lexicon_revision: u64,
    ) -> &[usize] {
        let col_only = self.collisions_only && collisions.has_any();
        if !self.cache_valid
            || self.cached_revision != lexicon_revision
            || self.cached_query != self.search_query
            || self.cached_pos != self.pos_filter
            || self.cached_collisions_only != col_only
        {
            let mut filtered = dict.filter_indices(&self.search_query, &self.pos_filter);
            if col_only {
                filtered.retain(|&idx| collisions.has_collision(idx));
            }
            self.cached_indices = filtered;
            self.cached_revision = lexicon_revision;
            self.cached_query = self.search_query.clone();
            self.cached_pos = self.pos_filter.clone();
            self.cached_collisions_only = col_only;
            self.cache_valid = true;
        }
        &self.cached_indices
    }

    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        dict: &Dictionary,
        selected_index: Option<usize>,
        collisions: &CollisionReport,
        lexicon_revision: u64,
        vim: &mut VimNavState,
    ) -> ListAction {
        let mut action = ListAction::None;

        ui.horizontal(|ui| {
            let title_col = if vim.area == ActiveArea::Lexicon {
                theme::ACCENT_WHITE
            } else {
                theme::TEXT_PRIMARY
            };
            ui.heading(egui::RichText::new("Lexicon").color(title_col));
            if vim.area == ActiveArea::Lexicon {
                ui.label(egui::RichText::new("●").small().color(theme::ACCENT_WHITE));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(theme::primary_button("+ New")).clicked() {
                    action = ListAction::CreateNew;
                }
            });
        });
        ui.separator();

        ui.horizontal(|ui| {
            label_with_tooltip(ui, "Search:", &LIST_SEARCH);
            let search_resp = ui.text_edit_singleline(&mut self.search_query);
            if vim.request_focus_search {
                search_resp.request_focus();
                vim.request_focus_search = false;
            }
            if search_resp.gained_focus() {
                vim.area = ActiveArea::Lexicon;
                vim.mode = VimMode::Insert;
            }
        });

        ui.horizontal(|ui| {
            let pos_focused = vim.area == ActiveArea::PosFilter;
            label_with_tooltip(ui, "POS:", &LIST_POS_FILTER);
            let combo_resp = egui::Frame::NONE
                .stroke(if pos_focused {
                    egui::Stroke::new(1.5, theme::ACCENT_WHITE)
                } else {
                    egui::Stroke::NONE
                })
                .corner_radius(egui::CornerRadius::same(4))
                .show(ui, |ui| {
                    egui::ComboBox::from_id_salt("pos_filter_combo")
                        .selected_text(&self.pos_filter)
                        .show_ui(ui, |ui| {
                            for &pos in POS_FILTER_OPTIONS {
                                ui.selectable_value(&mut self.pos_filter, pos.to_string(), pos);
                            }
                        });
                });
            if combo_resp.response.clicked() {
                vim.area = ActiveArea::PosFilter;
            }
        });

        ui.add_space(4.0);
        if collisions.has_any() {
            ui.checkbox(&mut self.collisions_only, "Collisions only");
        } else {
            self.collisions_only = false;
        }
        let filtered_len = self
            .filtered_indices(dict, collisions, lexicon_revision)
            .len();
        ui.label(
            egui::RichText::new(format!(
                "Showing {} of {} entries",
                filtered_len,
                dict.lexicon.len()
            ))
            .color(theme::TEXT_MUTED)
            .small(),
        );
        ui.separator();

        let do_scroll = std::mem::take(&mut self.scroll_to_selected);
        let row_height = ui.text_style_height(&egui::TextStyle::Body) + 6.0;
        let spacing_y = ui.spacing().item_spacing.y;

        // Compute target scroll offset if keyboard navigation requested scroll-to-selected
        let mut scroll_area = egui::ScrollArea::vertical().auto_shrink([false, false]);
        if do_scroll {
            if let Some(sel) = selected_index {
                if let Some(pos) = self.cached_indices.iter().position(|&idx| idx == sel) {
                    let target_y = (pos as f32) * (row_height + spacing_y);
                    scroll_area = scroll_area.vertical_scroll_offset(
                        (target_y - ui.available_height() * 0.4).max(0.0),
                    );
                }
            }
        }

        scroll_area.show_rows(ui, row_height, filtered_len, |ui, row_range| {
            for row_i in row_range {
                let idx = self.cached_indices[row_i];
                let entry = &dict.lexicon[idx];
                let is_selected = selected_index == Some(idx);
                let has_ipa_col = collisions.has_ipa_collision(idx);
                let has_gloss_col = collisions.has_gloss_collision(idx);
                let label = format!(
                    "{}  {} — {}",
                    entry.id,
                    if entry.lemma.is_empty() { "<unnamed>" } else { &entry.lemma },
                    entry.primary_gloss()
                );

                ui.horizontal(|ui| {
                    ui.set_min_height(row_height);
                    if has_ipa_col || has_gloss_col {
                        let (badge_col, tip) = match (has_ipa_col, has_gloss_col) {
                            (true, true) => (
                                egui::Color32::from_rgb(245, 95, 85),
                                "IPA and Gloss collision with another entry",
                            ),
                            (true, false) => (
                                egui::Color32::from_rgb(245, 115, 75),
                                "IPA collision with another entry",
                            ),
                            (false, true) => (
                                egui::Color32::from_rgb(240, 185, 65),
                                "Gloss collision with another entry",
                            ),
                            _ => (theme::TEXT_MUTED, ""),
                        };
                        ui.label(egui::RichText::new("⚠").color(badge_col).strong())
                            .on_hover_text(tip);
                    }
                    let row_resp = ui.selectable_label(is_selected, label);
                    if row_resp.clicked() {
                        action = ListAction::Select(idx);
                        vim.area = ActiveArea::Lexicon;
                        vim.mode = VimMode::Normal;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("x").on_hover_text("Delete entry").clicked() {
                            action = ListAction::Delete(idx);
                        }
                    });
                });
            }
        });

        action
    }

    /// Cycles the POS filter option by `delta` (`+1` or `-1`).
    pub fn step_pos_filter(&mut self, delta: isize) {
        let cur = POS_FILTER_OPTIONS
            .iter()
            .position(|&p| p == self.pos_filter)
            .unwrap_or(0) as isize;
        let len = POS_FILTER_OPTIONS.len() as isize;
        let next = (cur + delta).rem_euclid(len) as usize;
        self.pos_filter = POS_FILTER_OPTIONS[next].to_string();
    }
}
