use crate::audio::AudioPlayer;
use crate::phonology::{
    PhonemeEntry, CONSONANT_INVENTORY, PITCH_ACCENT_INVENTORY, VOWEL_INVENTORY,
};
use crate::ui::keybinds::{ActiveArea, VimNavState};
use crate::ui::theme;
use eframe::egui;

#[derive(Clone, Copy, PartialEq)]
struct HoveredExample {
    id: egui::Id,
    anchor_pos: egui::Pos2,
    entry: &'static PhonemeEntry,
}

/// Right-hand reference panel for Raven_Lang phonemes, pitch accents, audio playback, and examples.
#[derive(Default)]
pub struct PhonemesPanel {
    active_example: Option<HoveredExample>,
    pub scroll_to_cursor: bool,
}

impl PhonemesPanel {
    /// Total selectable rows across Vowels, Consonants, and Pitch Accents.
    pub fn total_items() -> usize {
        VOWEL_INVENTORY.len() + CONSONANT_INVENTORY.len() + PITCH_ACCENT_INVENTORY.len()
    }

    pub fn keybind_at(idx: usize) -> Option<&'static str> {
        let v_len = VOWEL_INVENTORY.len();
        let c_len = CONSONANT_INVENTORY.len();
        if idx < v_len {
            VOWEL_INVENTORY[idx].keybind
        } else if idx < v_len + c_len {
            CONSONANT_INVENTORY[idx - v_len].keybind
        } else {
            PITCH_ACCENT_INVENTORY
                .get(idx - v_len - c_len)
                .map(|p| p.keybind)
        }
    }

    pub fn entry_at(idx: usize) -> Option<&'static PhonemeEntry> {
        let v_len = VOWEL_INVENTORY.len();
        let c_len = CONSONANT_INVENTORY.len();
        if idx < v_len {
            Some(&VOWEL_INVENTORY[idx])
        } else if idx < v_len + c_len {
            Some(&CONSONANT_INVENTORY[idx - v_len])
        } else {
            None
        }
    }

    /// Renders the phonemes helper side panel and invokes `on_insert` when a keybind is clicked.
    pub fn show(
        &mut self,
        ctx: &egui::Context,
        audio: &AudioPlayer,
        vim: &mut VimNavState,
        mut on_insert: impl FnMut(&str),
    ) {
        let mut next_hovered: Option<HoveredExample> = None;
        let mut kb_selected_anchor: Option<HoveredExample> = None;
        let is_focused = vim.area == ActiveArea::Phonemes;
        let do_scroll = std::mem::take(&mut self.scroll_to_cursor);

        egui::SidePanel::right("phonemes_reference_panel")
            .min_width(185.0)
            .default_width(220.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.heading(egui::RichText::new("Phonemes").color(theme::ACCENT_WHITE));
                    if is_focused {
                        ui.label(egui::RichText::new("●").small().color(theme::ACCENT_WHITE));
                    }
                });
                ui.label(
                    egui::RichText::new("keybind • ▶ sound • (e) examples")
                        .small()
                        .color(theme::TEXT_MUTED),
                );
                ui.separator();

                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.strong(format!("Vowels ({})", VOWEL_INVENTORY.len()));
                    ui.add_space(2.0);
                    render_phoneme_table(
                        ui,
                        "vowel_grid",
                        0,
                        VOWEL_INVENTORY,
                        audio,
                        is_focused,
                        do_scroll,
                        vim,
                        &mut self.active_example,
                        &mut next_hovered,
                        &mut kb_selected_anchor,
                        &mut on_insert,
                    );

                    ui.add_space(10.0);
                    ui.strong(format!("Consonants ({})", CONSONANT_INVENTORY.len()));
                    ui.add_space(2.0);
                    render_phoneme_table(
                        ui,
                        "consonant_grid",
                        VOWEL_INVENTORY.len(),
                        CONSONANT_INVENTORY,
                        audio,
                        is_focused,
                        do_scroll,
                        vim,
                        &mut self.active_example,
                        &mut next_hovered,
                        &mut kb_selected_anchor,
                        &mut on_insert,
                    );

                    ui.add_space(10.0);
                    ui.strong(format!("Pitch Accents ({})", PITCH_ACCENT_INVENTORY.len()));
                    ui.add_space(2.0);
                    render_pitch_accent_table(
                        ui,
                        VOWEL_INVENTORY.len() + CONSONANT_INVENTORY.len(),
                        is_focused,
                        do_scroll,
                        vim,
                        &mut on_insert,
                    );
                });
            });

        // Keyboard-driven `(e)` popup takes priority when open via `e` keybind.
        let display_target = if vim.phoneme_example_open {
            kb_selected_anchor.or(next_hovered).or(self.active_example)
        } else {
            next_hovered.or(self.active_example)
        };

        let mut popup_hovered = false;
        if let Some(target) = display_target {
            let popup_id = egui::Id::new("example_words_popup");
            let area_resp = egui::Area::new(popup_id)
                .kind(egui::UiKind::Popup)
                .order(egui::Order::Tooltip)
                .pivot(egui::Align2::CENTER_BOTTOM)
                .fixed_pos(target.anchor_pos)
                .constrain(true)
                .show(ctx, |ui| {
                    egui::Frame::popup(ui.style())
                        .fill(theme::BG_SURFACE)
                        .stroke(egui::Stroke::new(1.0, theme::BORDER_STRONG))
                        .inner_margin(egui::Margin::same(8))
                        .show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing.x = 2.0;
                                let len = target.entry.examples.len();
                                for (i, ex) in target.entry.examples.iter().enumerate() {
                                    let kb_highlighted = vim.phoneme_example_open
                                        && vim.phoneme_example_cursor == i;
                                    let text = if kb_highlighted {
                                        egui::RichText::new(ex.word)
                                            .color(theme::ACCENT_BLACK)
                                            .background_color(theme::ACCENT_WHITE)
                                            .strong()
                                    } else {
                                        egui::RichText::new(ex.word)
                                            .color(theme::ACCENT_WHITE)
                                            .underline()
                                    };
                                    let word_btn = ui
                                        .add(egui::Button::new(text).frame(false))
                                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                                        .on_hover_text(format!("[{}] Click to play", ex.lang));

                                    if word_btn.clicked() {
                                        audio.play(ex.sound_file);
                                    }

                                    if i + 1 < len {
                                        ui.label(
                                            egui::RichText::new(", ").color(theme::TEXT_MUTED),
                                        );
                                    }
                                }
                            });
                        });
                });

            let pointer_in_popup = ctx.input(|i| {
                i.pointer
                    .hover_pos()
                    .is_some_and(|p| area_resp.response.rect.expand(10.0).contains(p))
            });
            popup_hovered = pointer_in_popup || area_resp.response.hovered();
        }

        self.active_example = if next_hovered.is_some() {
            next_hovered
        } else if popup_hovered {
            self.active_example
        } else {
            None
        };
    }
}

#[allow(clippy::too_many_arguments)]
fn render_phoneme_table(
    ui: &mut egui::Ui,
    id: &str,
    base_idx: usize,
    entries: &'static [PhonemeEntry],
    audio: &AudioPlayer,
    is_focused: bool,
    do_scroll: bool,
    vim: &mut VimNavState,
    active_example: &mut Option<HoveredExample>,
    next_hovered: &mut Option<HoveredExample>,
    kb_selected_anchor: &mut Option<HoveredExample>,
    on_insert: &mut impl FnMut(&str),
) {
    egui::Grid::new(id)
        .striped(true)
        .spacing([6.0, 3.0])
        .num_columns(4)
        .show(ui, |ui| {
            for (local_i, entry) in entries.iter().enumerate() {
                let global_idx = base_idx + local_i;
                let row_selected = is_focused && vim.phoneme_cursor == global_idx;

                if let Some(kb) = entry.keybind {
                    let btn = if row_selected {
                        egui::Button::new(
                            egui::RichText::new(kb)
                                .monospace()
                                .size(12.0)
                                .color(theme::ACCENT_BLACK)
                                .strong(),
                        )
                        .fill(theme::ACCENT_WHITE)
                        .min_size(egui::vec2(34.0, 18.0))
                    } else {
                        egui::Button::new(egui::RichText::new(kb).monospace().size(12.0))
                            .min_size(egui::vec2(34.0, 18.0))
                    };
                    let btn_resp = ui
                        .add(btn)
                        .on_hover_text(format!("Insert \"{kb}\" into Lemma"));
                    if row_selected && do_scroll {
                        btn_resp.scroll_to_me(Some(egui::Align::Center));
                    }
                    if btn_resp.clicked() {
                        vim.area = ActiveArea::Phonemes;
                        vim.phoneme_cursor = global_idx;
                        on_insert(kb);
                    }
                } else {
                    let lbl_resp = ui.label(
                        egui::RichText::new("—")
                            .color(if row_selected {
                                theme::ACCENT_WHITE
                            } else {
                                theme::TEXT_MUTED
                            })
                            .monospace(),
                    );
                    if row_selected && do_scroll {
                        lbl_resp.scroll_to_me(Some(egui::Align::Center));
                    }
                }

                ui.label(
                    egui::RichText::new(format!("/{}/", entry.ipa))
                        .size(14.0)
                        .color(if row_selected {
                            theme::ACCENT_WHITE
                        } else {
                            theme::TEXT_PRIMARY
                        }),
                );

                if play_icon_button(ui, 18.0)
                    .on_hover_text(format!("Play /{}/", entry.ipa))
                    .clicked()
                {
                    vim.area = ActiveArea::Phonemes;
                    vim.phoneme_cursor = global_idx;
                    audio.play(entry.sound_file);
                }

                let row_id = ui.make_persistent_id((id, entry.ipa));
                let is_active = active_example
                    .as_ref()
                    .is_some_and(|active| active.id == row_id)
                    || (row_selected && vim.phoneme_example_open);
                let resp = example_circle_button(ui, 18.0, is_active);
                if row_selected && vim.phoneme_example_open {
                    *kb_selected_anchor = Some(HoveredExample {
                        id: row_id,
                        anchor_pos: egui::pos2(resp.rect.center().x, resp.rect.top() - 4.0),
                        entry,
                    });
                }
                if resp.hovered() {
                    let anchor_pos = if let Some(active) =
                        active_example.as_ref().filter(|a| a.id == row_id)
                    {
                        active.anchor_pos
                    } else {
                        let cursor_x = ui
                            .ctx()
                            .pointer_hover_pos()
                            .map_or(resp.rect.center().x, |p| p.x);
                        egui::pos2(cursor_x, resp.rect.top() - 2.0)
                    };
                    *next_hovered = Some(HoveredExample {
                        id: row_id,
                        anchor_pos,
                        entry,
                    });
                }

                ui.end_row();
            }
        });
}

fn render_pitch_accent_table(
    ui: &mut egui::Ui,
    base_idx: usize,
    is_focused: bool,
    do_scroll: bool,
    vim: &mut VimNavState,
    on_insert: &mut impl FnMut(&str),
) {
    egui::Grid::new("pitch_accent_grid")
        .striped(true)
        .spacing([6.0, 3.0])
        .num_columns(2)
        .show(ui, |ui| {
            for (local_i, pitch) in PITCH_ACCENT_INVENTORY.iter().enumerate() {
                let global_idx = base_idx + local_i;
                let row_selected = is_focused && vim.phoneme_cursor == global_idx;

                let btn = if row_selected {
                    egui::Button::new(
                        egui::RichText::new(pitch.keybind)
                            .monospace()
                            .size(12.0)
                            .color(theme::ACCENT_BLACK)
                            .strong(),
                    )
                    .fill(theme::ACCENT_WHITE)
                    .min_size(egui::vec2(34.0, 18.0))
                } else {
                    egui::Button::new(egui::RichText::new(pitch.keybind).monospace().size(12.0))
                        .min_size(egui::vec2(34.0, 18.0))
                };
                let btn_resp = ui
                    .add(btn)
                    .on_hover_text(format!(
                        "Insert \"{}\" into Lemma ({})",
                        pitch.keybind, pitch.anchor_hint
                    ));
                if row_selected && do_scroll {
                    btn_resp.scroll_to_me(Some(egui::Align::Center));
                }
                if btn_resp.clicked() {
                    vim.area = ActiveArea::Phonemes;
                    vim.phoneme_cursor = global_idx;
                    on_insert(pitch.keybind);
                }

                ui.label(
                    egui::RichText::new(pitch.label)
                        .size(12.5)
                        .color(if row_selected {
                            theme::ACCENT_WHITE
                        } else {
                            theme::TEXT_PRIMARY
                        }),
                )
                .on_hover_text(pitch.anchor_hint);

                ui.end_row();
            }
        });
}

/// Compact circular play icon button.
fn play_icon_button(ui: &mut egui::Ui, size: f32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let visuals = ui.style().interact(&response);
        let center = rect.center();
        let radius = size * 0.45;
        let (fill, stroke, icon_color) = if response.hovered() {
            (
                theme::ACCENT_WHITE,
                egui::Stroke::new(1.0, theme::ACCENT_WHITE),
                theme::ACCENT_BLACK,
            )
        } else {
            (theme::BG_ELEVATED, visuals.bg_stroke, theme::TEXT_PRIMARY)
        };
        ui.painter().circle(center, radius, fill, stroke);

        let r = radius * 0.48;
        let p1 = egui::pos2(center.x - r * 0.55, center.y - r * 0.85);
        let p2 = egui::pos2(center.x - r * 0.55, center.y + r * 0.85);
        let p3 = egui::pos2(center.x + r * 0.95, center.y);
        ui.painter().add(egui::Shape::convex_polygon(
            vec![p1, p2, p3],
            icon_color,
            egui::Stroke::NONE,
        ));
    }
    response
}

/// Single `(e)` circle icon; turns bright `#fff` with `#000` glyph when hovered or active.
fn example_circle_button(ui: &mut egui::Ui, size: f32, is_active: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    let active = response.hovered() || is_active;
    if ui.is_rect_visible(rect) {
        let visuals = ui.style().interact(&response);
        let center = rect.center();
        let radius = size * 0.45;
        let (fill, stroke, text_color) = if active {
            (
                theme::ACCENT_WHITE,
                egui::Stroke::new(1.2, theme::ACCENT_WHITE),
                theme::ACCENT_BLACK,
            )
        } else {
            (theme::BG_ELEVATED, visuals.bg_stroke, theme::TEXT_PRIMARY)
        };
        ui.painter().circle(center, radius, fill, stroke);
        ui.painter().text(
            center - egui::vec2(0.0, 0.5),
            egui::Align2::CENTER_CENTER,
            "e",
            egui::FontId::proportional(size * 0.62),
            text_color,
        );
    }
    response
}
