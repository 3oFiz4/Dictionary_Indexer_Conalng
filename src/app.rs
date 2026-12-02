use crate::audio::AudioPlayer;
use crate::models::{CollisionReport, Dictionary, Example, LexiconEntry, Sense};
use crate::phonology::{ipa_to_ravenscript, lemma_to_ipa_formatted};
use crate::storage::DictionaryRepository;
use crate::ui::editor_panel::{EntryEditorPanel, ORIGIN_OPTIONS, POS_OPTIONS};
use crate::ui::keybinds::{
    handle_text_edit_vim, render_keybind_help_window, ActiveArea, EditorTarget, VimMode,
    VimNavState,
};
use crate::ui::list_panel::{LexiconListPanel, ListAction};
use crate::ui::phonemes_panel::PhonemesPanel;
use crate::ui::theme;
use crate::ui::tooltips::{label_with_tooltip, META_LANGUAGE};
use crate::ui::translator_panel::TranslatorPanel;
use eframe::egui;
use std::path::PathBuf;

/// Lightweight per-operation undo record (avoids cloning the entire lexicon every frame).
enum UndoAction {
    EditEntry {
        idx: usize,
        prev: LexiconEntry,
        prev_sel: Option<usize>,
    },
    AddEntry {
        idx: usize,
        prev_sel: Option<usize>,
    },
    RemoveEntry {
        idx: usize,
        entry: LexiconEntry,
        prev_sel: Option<usize>,
    },
}

/// Top-level OOP application controller coordinating state, storage, and UI panels.
pub struct DictionaryApp {
    dict: Dictionary,
    repo: DictionaryRepository,
    list_panel: LexiconListPanel,
    editor_panel: EntryEditorPanel,
    phonemes_panel: PhonemesPanel,
    translator_panel: TranslatorPanel,
    audio: AudioPlayer,
    vim: VimNavState,
    selected_index: Option<usize>,
    dirty: bool,
    status_message: String,
    show_phonemes: bool,
    show_translator: bool,
    show_collisions: bool,
    show_llm_preview: bool,
    llm_preview_text: String,
    undo_stack: Vec<UndoAction>,
    lexicon_revision: u64,
    collisions: CollisionReport,
    collisions_revision: u64,
}

impl DictionaryApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let default_path = PathBuf::from("example.json");
        let mut repo = DictionaryRepository::new(None);
        let (dict, status_message) = if default_path.exists() {
            match repo.load(&default_path) {
                Ok(d) => (d, format!("Loaded {}", default_path.display())),
                Err(e) => (Dictionary::new("Rive"), e),
            }
        } else {
            (Dictionary::new("Rive"), "Started new Rive dictionary".to_string())
        };

        let selected_index = if dict.lexicon.is_empty() { None } else { Some(0) };
        let collisions = dict.detect_collisions();

        Self {
            dict,
            repo,
            list_panel: LexiconListPanel::default(),
            editor_panel: EntryEditorPanel::default(),
            phonemes_panel: PhonemesPanel::default(),
            translator_panel: TranslatorPanel::default(),
            audio: AudioPlayer::new(),
            vim: VimNavState::default(),
            selected_index,
            dirty: false,
            status_message,
            show_phonemes: false,
            show_translator: false,
            show_collisions: false,
            show_llm_preview: false,
            llm_preview_text: String::new(),
            undo_stack: Vec::new(),
            lexicon_revision: 1,
            collisions,
            collisions_revision: 1,
        }
    }

    fn bump_revision(&mut self) {
        self.lexicon_revision = self.lexicon_revision.wrapping_add(1);
    }

    fn ensure_collisions_fresh(&mut self) {
        if self.collisions_revision != self.lexicon_revision {
            self.collisions = self.dict.detect_collisions();
            self.collisions_revision = self.lexicon_revision;
        }
    }

    fn open_file(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("JSON Dictionary", &["json"])
            .pick_file()
        {
            match self.repo.load(&path) {
                Ok(dict) => {
                    self.dict = dict;
                    self.selected_index = if self.dict.lexicon.is_empty() {
                        None
                    } else {
                        Some(0)
                    };
                    self.dirty = false;
                    self.undo_stack.clear();
                    self.bump_revision();
                    self.status_message = format!("Loaded {}", path.display());
                }
                Err(e) => self.status_message = e,
            }
        }
    }

    fn save_file(&mut self) {
        match self.repo.save(&mut self.dict) {
            Ok(path) => {
                self.dirty = false;
                self.status_message = format!("Saved to {}", path.display());
            }
            Err(_) => self.save_file_as(),
        }
    }

    fn save_file_as(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("JSON Dictionary", &["json"])
            .set_file_name("dictionary.json")
            .save_file()
        {
            match self.repo.save_as(&mut self.dict, &path) {
                Ok(()) => {
                    self.dirty = false;
                    self.status_message = format!("Saved to {}", path.display());
                }
                Err(e) => self.status_message = e,
            }
        }
    }

    fn add_new_entry(&mut self) {
        let prev_sel = self.selected_index;
        let entry = LexiconEntry::new_blank(self.dict.next_id());
        let idx = self.dict.add_entry(entry);
        self.push_undo_action(UndoAction::AddEntry { idx, prev_sel });
        self.selected_index = Some(idx);
        self.dirty = true;
        self.bump_revision();
        self.list_panel.scroll_to_selected = true;
        self.status_message = format!("Created {}", self.dict.lexicon[idx].id);
    }

    fn delete_entry(&mut self, idx: usize) {
        let prev_sel = self.selected_index;
        if let Some(removed) = self.dict.remove_entry(idx) {
            let label = format!("Deleted {} ({})", removed.lemma, removed.id);
            self.push_undo_action(UndoAction::RemoveEntry {
                idx,
                entry: removed,
                prev_sel,
            });
            self.dirty = true;
            self.bump_revision();
            self.status_message = label;
            self.selected_index = if self.dict.lexicon.is_empty() {
                None
            } else {
                Some(idx.min(self.dict.lexicon.len() - 1))
            };
        }
    }

    fn insert_keybind_into_selected_lemma(&mut self, kb: &str) {
        if let Some(idx) = self.selected_index {
            if let Some(prev) = self.dict.lexicon.get(idx).cloned() {
                let prev_sel = self.selected_index;
                if let Some(entry) = self.dict.lexicon.get_mut(idx) {
                    entry.lemma.push_str(kb);
                    entry.ipa = lemma_to_ipa_formatted(&entry.lemma);
                    entry.script = ipa_to_ravenscript(&entry.ipa);
                }
                self.push_undo_action(UndoAction::EditEntry {
                    idx,
                    prev,
                    prev_sel,
                });
                self.dirty = true;
                self.bump_revision();
            }
        }
    }

    fn push_undo_action(&mut self, action: UndoAction) {
        const MAX_UNDO: usize = 50;
        if self.undo_stack.len() >= MAX_UNDO {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push(action);
    }

    fn undo(&mut self) {
        if let Some(action) = self.undo_stack.pop() {
            match action {
                UndoAction::EditEntry {
                    idx,
                    prev,
                    prev_sel,
                } => {
                    if idx < self.dict.lexicon.len() {
                        self.dict.lexicon[idx] = prev;
                    }
                    self.selected_index = prev_sel;
                }
                UndoAction::AddEntry { idx, prev_sel } => {
                    if idx < self.dict.lexicon.len() {
                        self.dict.lexicon.remove(idx);
                    }
                    self.selected_index = prev_sel;
                }
                UndoAction::RemoveEntry {
                    idx,
                    entry,
                    prev_sel,
                } => {
                    let pos = idx.min(self.dict.lexicon.len());
                    self.dict.lexicon.insert(pos, entry);
                    self.selected_index = prev_sel;
                }
            }
            self.dirty = true;
            self.bump_revision();
            self.status_message = "Undid last change".to_string();
        } else {
            self.status_message = "Nothing to undo".to_string();
        }
    }

    fn move_lexicon_selection(&mut self, delta: isize) {
        self.ensure_collisions_fresh();
        let filtered = self.list_panel.filtered_indices(
            &self.dict,
            &self.collisions,
            self.lexicon_revision,
        );
        if filtered.is_empty() {
            return;
        }
        let cur_pos = self
            .selected_index
            .and_then(|sel| filtered.iter().position(|&idx| idx == sel))
            .unwrap_or(0) as isize;
        let next_pos = (cur_pos + delta).clamp(0, filtered.len() as isize - 1) as usize;
        self.selected_index = Some(filtered[next_pos]);
        self.list_panel.scroll_to_selected = true;
    }

    fn handle_vim_shortcuts(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        if !self.vim.pending.is_empty() && now - self.vim.pending_time > 1.2 {
            self.vim.pending.clear();
        }

        // Ctrl shortcuts work in both Normal and Insert modes.
        let mut ctrl_s = false;
        let mut ctrl_shift_s = false;
        let mut ctrl_o = false;
        let mut ctrl_r = false;
        let mut esc_pressed = false;
        let mut typed_chars: Vec<char> = Vec::new();

        ctx.input(|i| {
            for ev in &i.events {
                if let egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } = ev
                {
                    if modifiers.ctrl && *key == egui::Key::S {
                        if modifiers.shift {
                            ctrl_shift_s = true;
                        } else {
                            ctrl_s = true;
                        }
                    } else if modifiers.ctrl && *key == egui::Key::O {
                        ctrl_o = true;
                    } else if modifiers.ctrl && *key == egui::Key::R {
                        ctrl_r = true;
                    } else if *key == egui::Key::Escape {
                        esc_pressed = true;
                    }
                } else if let egui::Event::Text(text) = ev {
                    if !i.modifiers.ctrl && !i.modifiers.alt {
                        typed_chars.extend(text.chars());
                    }
                }
            }
        });

        if ctrl_shift_s {
            self.save_file_as();
            return;
        }
        if ctrl_s {
            self.save_file();
            return;
        }
        if ctrl_o {
            self.open_file();
            return;
        }
        if ctrl_r {
            self.vim.mode = VimMode::Insert;
            self.vim.request_focus_language = true;
            return;
        }

        if esc_pressed {
            ctx.memory_mut(|m| {
                if let Some(id) = m.focused() {
                    m.surrender_focus(id);
                }
            });
            self.vim.mode = VimMode::Normal;
            self.vim.pending.clear();
            self.vim.phoneme_example_open = false;
            self.vim.show_help = false;
            return;
        }

        if self.vim.mode == VimMode::Insert || ctx.wants_keyboard_input() {
            return;
        }

        for ch in typed_chars {
            match self.vim.pending.as_str() {
                "g" => {
                    self.vim.pending.clear();
                    match ch {
                        'l' => {
                            self.vim.area = ActiveArea::Lexicon;
                            self.vim.phoneme_example_open = false;
                        }
                        'p' => {
                            if self.show_phonemes {
                                self.show_phonemes = false;
                                self.vim.phoneme_example_open = false;
                                if self.vim.area == ActiveArea::Phonemes {
                                    self.vim.area = ActiveArea::Lexicon;
                                }
                            } else {
                                self.show_phonemes = true;
                                self.vim.area = ActiveArea::Phonemes;
                            }
                        }
                        'P' => {
                            self.vim.area = ActiveArea::PosFilter;
                        }
                        'f' => {
                            if self.selected_index.is_some() {
                                self.vim.area = ActiveArea::Editor;
                                self.vim.editor_on_value = false;
                                self.vim.phoneme_example_open = false;
                            }
                        }
                        'g' => match self.vim.area {
                            ActiveArea::Lexicon => {
                                let filtered = self.dict.filter_indices(
                                    &self.list_panel.search_query,
                                    &self.list_panel.pos_filter,
                                );
                                if let Some(&first) = filtered.first() {
                                    self.selected_index = Some(first);
                                    self.list_panel.scroll_to_selected = true;
                                }
                            }
                            ActiveArea::Phonemes => {
                                self.vim.phoneme_cursor = 0;
                                self.phonemes_panel.scroll_to_cursor = true;
                            }
                            _ => {}
                        },
                        _ => {}
                    }
                }
                "z" => {
                    self.vim.pending.clear();
                    match ch {
                        'E' => EntryEditorPanel::toggle_etymology(ctx),
                        'C' => EntryEditorPanel::toggle_core(ctx),
                        '1'..='9' => {
                            let s_idx = (ch as u8 - b'1') as usize;
                            if let Some(entry_idx) = self.selected_index {
                                if let Some(entry) = self.dict.lexicon.get(entry_idx) {
                                    if s_idx < entry.senses.len() {
                                        EntryEditorPanel::toggle_sense(ctx, s_idx);
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                }
                ":" => {
                    self.vim.pending.clear();
                    if ch == 'h' {
                        self.vim.show_help = !self.vim.show_help;
                    }
                }
                "a" if self.vim.area == ActiveArea::Editor => {
                    self.vim.pending.clear();
                    if let Some(entry_idx) = self.selected_index {
                        let cur_sense = self
                            .dict
                            .lexicon
                            .get(entry_idx)
                            .and_then(|e| {
                                let targets = EntryEditorPanel::visible_targets(ctx, e);
                                targets
                                    .get(self.vim.editor_cursor)
                                    .and_then(|t| t.sense_index())
                            })
                            .unwrap_or(0);
                        if let Some(entry) = self.dict.lexicon.get_mut(entry_idx) {
                            match ch {
                                's' => {
                                    entry.senses.push(Sense::new_blank());
                                    self.dirty = true;
                                }
                                'e' => {
                                    if let Some(sense) = entry.senses.get_mut(cur_sense) {
                                        sense.examples.push(Example::new_blank());
                                        self.dirty = true;
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                }
                _ => {
                    self.vim.pending.clear();
                    if matches!(ch, 'g' | 'z' | ':') {
                        self.vim.pending.push(ch);
                        self.vim.pending_time = now;
                        continue;
                    }

                    if ch == 'u' {
                        self.undo();
                        continue;
                    }

                    match self.vim.area {
                        ActiveArea::Lexicon => match ch {
                            'j' => self.move_lexicon_selection(1),
                            'k' => self.move_lexicon_selection(-1),
                            'G' => {
                                let filtered = self.dict.filter_indices(
                                    &self.list_panel.search_query,
                                    &self.list_panel.pos_filter,
                                );
                                if let Some(&last) = filtered.last() {
                                    self.selected_index = Some(last);
                                    self.list_panel.scroll_to_selected = true;
                                }
                            }
                            'l' | 'o' => {
                                if self.selected_index.is_some() {
                                    self.vim.area = ActiveArea::Editor;
                                    self.vim.editor_on_value = false;
                                }
                            }
                            'a' => self.add_new_entry(),
                            'd' => {
                                if let Some(idx) = self.selected_index {
                                    self.delete_entry(idx);
                                }
                            }
                            '/' => {
                                self.vim.mode = VimMode::Insert;
                                self.vim.request_focus_search = true;
                            }
                            _ => {}
                        },
                        ActiveArea::PosFilter => match ch {
                            'j' => self.list_panel.step_pos_filter(1),
                            'k' => self.list_panel.step_pos_filter(-1),
                            'l' => self.vim.area = ActiveArea::Lexicon,
                            'h' => self.vim.area = ActiveArea::Lexicon,
                            _ => {}
                        },
                        ActiveArea::Phonemes => {
                            if self.vim.phoneme_example_open {
                                match ch {
                                    'j' => {
                                        self.vim.phoneme_example_cursor =
                                            (self.vim.phoneme_example_cursor + 1).min(4);
                                    }
                                    'k' => {
                                        self.vim.phoneme_example_cursor =
                                            self.vim.phoneme_example_cursor.saturating_sub(1);
                                    }
                                    'l' => {
                                        if let Some(entry) =
                                            PhonemesPanel::entry_at(self.vim.phoneme_cursor)
                                        {
                                            let ex = &entry.examples
                                                [self.vim.phoneme_example_cursor.min(4)];
                                            self.audio.play(ex.sound_file);
                                        }
                                    }
                                    'h' => {
                                        self.vim.phoneme_example_open = false;
                                    }
                                    _ => {}
                                }
                            } else {
                                let max_idx = PhonemesPanel::total_items().saturating_sub(1);
                                match ch {
                                    'j' => {
                                        self.vim.phoneme_cursor =
                                            (self.vim.phoneme_cursor + 1).min(max_idx);
                                        self.phonemes_panel.scroll_to_cursor = true;
                                    }
                                    'G' => {
                                        self.vim.phoneme_cursor = max_idx;
                                        self.phonemes_panel.scroll_to_cursor = true;
                                    }
                                    'k' => {
                                        self.vim.phoneme_cursor =
                                            self.vim.phoneme_cursor.saturating_sub(1);
                                        self.phonemes_panel.scroll_to_cursor = true;
                                    }
                                    'p' => {
                                        if let Some(entry) =
                                            PhonemesPanel::entry_at(self.vim.phoneme_cursor)
                                        {
                                            self.audio.play(entry.sound_file);
                                        }
                                    }
                                    'i' => {
                                        if let Some(kb) =
                                            PhonemesPanel::keybind_at(self.vim.phoneme_cursor)
                                        {
                                            self.insert_keybind_into_selected_lemma(kb);
                                        }
                                    }
                                    'e' => {
                                        if PhonemesPanel::entry_at(self.vim.phoneme_cursor)
                                            .is_some()
                                        {
                                            self.vim.phoneme_example_open = true;
                                            self.vim.phoneme_example_cursor = 0;
                                        }
                                    }
                                    _ => {}
                                }
                            }
                        }
                        ActiveArea::Editor => match ch {
                            'a' => {
                                self.vim.pending.push('a');
                                self.vim.pending_time = now;
                            }
                            'j' if !self.vim.editor_on_value => {
                                if let Some(entry_idx) = self.selected_index {
                                    if let Some(entry) = self.dict.lexicon.get(entry_idx) {
                                        let len = EntryEditorPanel::visible_targets(ctx, entry).len();
                                        if len > 0 {
                                            self.vim.editor_cursor =
                                                (self.vim.editor_cursor + 1).min(len - 1);
                                            self.editor_panel.scroll_to_target = true;
                                        }
                                    }
                                }
                            }
                            'k' if !self.vim.editor_on_value => {
                                self.vim.editor_cursor = self.vim.editor_cursor.saturating_sub(1);
                                self.editor_panel.scroll_to_target = true;
                            }
                            'l' => self.vim.editor_on_value = true,
                            'h' => self.vim.editor_on_value = false,
                            'i' if self.vim.editor_on_value => {
                                if let Some(entry_idx) = self.selected_index {
                                    if let Some(entry) = self.dict.lexicon.get_mut(entry_idx) {
                                        let targets = EntryEditorPanel::visible_targets(ctx, entry);
                                        if let Some(&target) = targets.get(self.vim.editor_cursor) {
                                            if target.is_text_editable() {
                                                if target == EditorTarget::CoreScript {
                                                    self.editor_panel.edit_raw_script = true;
                                                }
                                                self.vim.mode = VimMode::Insert;
                                                self.vim.request_focus_target = Some(target);
                                            } else {
                                                match target {
                                                    EditorTarget::SyntaxCanModify(s_idx) => {
                                                        if let Some(sense) =
                                                            entry.senses.get_mut(s_idx)
                                                        {
                                                            sense.syntax.can_modify =
                                                                if sense.syntax.can_modify.unwrap_or(false)
                                                                {
                                                                    None
                                                                } else {
                                                                    Some(true)
                                                                };
                                                            self.dirty = true;
                                                        }
                                                    }
                                                    EditorTarget::SensePos(s_idx) => {
                                                        if let Some(sense) =
                                                            entry.senses.get_mut(s_idx)
                                                        {
                                                            let cur = POS_OPTIONS
                                                                .iter()
                                                                .position(|&p| p == sense.pos)
                                                                .unwrap_or(0);
                                                            sense.pos = POS_OPTIONS
                                                                [(cur + 1) % POS_OPTIONS.len()]
                                                            .to_string();
                                                            self.dirty = true;
                                                        }
                                                    }
                                                    EditorTarget::EtymOrigin => {
                                                        let cur = ORIGIN_OPTIONS
                                                            .iter()
                                                            .position(|&o| o == entry.etymology.origin)
                                                            .unwrap_or(0);
                                                        entry.etymology.origin = ORIGIN_OPTIONS
                                                            [(cur + 1) % ORIGIN_OPTIONS.len()]
                                                        .to_string();
                                                        self.dirty = true;
                                                    }
                                                    _ => {}
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            'd' => {
                                if let Some(entry_idx) = self.selected_index {
                                    let s_idx = self.dict.lexicon.get(entry_idx).and_then(|e| {
                                        let targets = EntryEditorPanel::visible_targets(ctx, e);
                                        targets
                                            .get(self.vim.editor_cursor)
                                            .and_then(|t| t.sense_index())
                                    });
                                    if let (Some(s_idx), Some(entry)) =
                                        (s_idx, self.dict.lexicon.get_mut(entry_idx))
                                    {
                                        if s_idx < entry.senses.len() {
                                            entry.senses.remove(s_idx);
                                            self.dirty = true;
                                        }
                                    }
                                }
                            }
                            _ => {}
                        },
                    }
                }
            }
        }
    }
}

impl eframe::App for DictionaryApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_vim_shortcuts(ctx);
        self.ensure_collisions_fresh();

        // Keep VimMode in sync if user clicked away from all TextEdits.
        if self.vim.mode == VimMode::Insert
            && !ctx.wants_keyboard_input()
            && !self.vim.request_focus_search
            && !self.vim.request_focus_language
            && self.vim.request_focus_target.is_none()
        {
            self.vim.mode = VimMode::Normal;
        }

        egui::TopBottomPanel::top("top_bar")
            .frame(
                egui::Frame::side_top_panel(&ctx.style())
                    .fill(theme::BG_VOID)
                    .stroke(egui::Stroke::new(1.0, theme::BORDER_SUBTLE)),
            )
            .show(ctx, |ui| {
                ui.add_space(2.0);
                ui.horizontal(|ui| {
                    if ui.button("Open...").clicked() {
                        self.open_file();
                    }
                    let save_clicked = if self.dirty {
                        ui.add(theme::primary_button("Save")).clicked()
                    } else {
                        ui.button("Save").clicked()
                    };
                    if save_clicked {
                        self.save_file();
                    }
                    if ui.button("Save As...").clicked() {
                        self.save_file_as();
                    }
                    ui.separator();
                    if ui.add(theme::primary_button("+ Add Word")).clicked() {
                        self.add_new_entry();
                    }
                    if ui.button("LLM Compact View").clicked() {
                        self.llm_preview_text = self.dict.to_llm_compact();
                        self.show_llm_preview = true;
                    }
                    ui.separator();
                    label_with_tooltip(ui, "Language:", &META_LANGUAGE);
                    let lang_resp = ui.text_edit_singleline(&mut self.dict.meta.language);
                    if self.vim.request_focus_language {
                        lang_resp.request_focus();
                        self.vim.request_focus_language = false;
                    }
                    if lang_resp.gained_focus() {
                        self.vim.mode = VimMode::Insert;
                    }
                    if handle_text_edit_vim(ui, &lang_resp, &mut self.dict.meta.language, &mut self.vim)
                        || lang_resp.changed()
                    {
                        self.dirty = true;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button(":h Help").clicked() {
                            self.vim.show_help = !self.vim.show_help;
                        }
                        ui.toggle_value(&mut self.show_phonemes, "Phonemes");
                        ui.toggle_value(&mut self.show_translator, "Translator");
                        if self.collisions.has_any() {
                            let label = format!("⚠ Collisions ({})", self.collisions.total_groups());
                            let btn = egui::Button::new(
                                egui::RichText::new(label)
                                    .color(egui::Color32::from_rgb(255, 220, 120))
                                    .strong(),
                            )
                            .fill(egui::Color32::from_rgb(75, 42, 16))
                            .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(230, 150, 50)));
                            if ui.add(btn).clicked() {
                                self.show_collisions = !self.show_collisions;
                            }
                        }
                    });
                });
                ui.add_space(2.0);
            });

        egui::TopBottomPanel::bottom("status_bar")
            .frame(
                egui::Frame::side_top_panel(&ctx.style())
                    .fill(egui::Color32::from_rgb(16, 18, 26))
                    .stroke(egui::Stroke::new(1.0, theme::BORDER_SUBTLE)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let mode_bg = match self.vim.mode {
                        VimMode::Normal => egui::Color32::from_rgb(30, 90, 155),
                        VimMode::Insert => egui::Color32::from_rgb(32, 125, 74),
                    };
                    egui::Frame::new()
                        .fill(mode_bg)
                        .corner_radius(3.0)
                        .inner_margin(egui::Margin::symmetric(6, 2))
                        .show(ui, |ui| {
                            ui.label(
                                egui::RichText::new(self.vim.mode.label())
                                    .monospace()
                                    .color(egui::Color32::WHITE)
                                    .strong(),
                            );
                        });
                    egui::Frame::new()
                        .fill(egui::Color32::from_rgb(55, 45, 95))
                        .corner_radius(3.0)
                        .inner_margin(egui::Margin::symmetric(6, 2))
                        .show(ui, |ui| {
                            ui.label(
                                egui::RichText::new(self.vim.area.label())
                                    .monospace()
                                    .color(egui::Color32::from_rgb(230, 225, 255))
                                    .strong(),
                            );
                        });
                    if !self.vim.pending.is_empty() {
                        egui::Frame::new()
                            .fill(egui::Color32::from_rgb(145, 95, 20))
                            .corner_radius(3.0)
                            .inner_margin(egui::Margin::symmetric(6, 2))
                            .show(ui, |ui| {
                                ui.label(
                                    egui::RichText::new(format!("pending: {}", self.vim.pending))
                                        .monospace()
                                        .color(egui::Color32::WHITE)
                                        .strong(),
                                );
                            });
                    }
                    ui.separator();
                    let path_label = self
                        .repo
                        .current_path()
                        .map(|p| p.display().to_string())
                        .unwrap_or_else(|| "<unsaved>".to_string());
                    let dirty_mark = if self.dirty { " *" } else { "" };
                    ui.label(
                        egui::RichText::new(format!(
                            "{}{}  |  {}",
                            path_label, dirty_mark, self.status_message
                        ))
                        .color(theme::TEXT_MUTED),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(":h keybinds")
                                .monospace()
                                .small()
                                .color(theme::TEXT_MUTED),
                        );
                    });
                });
            });

        egui::SidePanel::left("lexicon_sidebar")
            .default_width(280.0)
            .show(ctx, |ui| {
                match self.list_panel.show(
                    ui,
                    &self.dict,
                    self.selected_index,
                    &self.collisions,
                    self.lexicon_revision,
                    &mut self.vim,
                ) {
                    ListAction::Select(idx) => self.selected_index = Some(idx),
                    ListAction::CreateNew => self.add_new_entry(),
                    ListAction::Delete(idx) => self.delete_entry(idx),
                    ListAction::None => {}
                }
            });

        if self.show_translator {
            if let Some(jump_idx) =
                self.translator_panel
                    .show(ctx, &self.dict, self.lexicon_revision, &mut self.vim)
            {
                self.selected_index = Some(jump_idx);
                self.list_panel.scroll_to_selected = true;
            }
        }

        if self.show_phonemes {
            let mut inserted: Option<String> = None;
            self.phonemes_panel
                .show(ctx, &self.audio, &mut self.vim, |kb| {
                    inserted = Some(kb.to_string());
                });
            if let Some(kb) = inserted {
                self.insert_keybind_into_selected_lemma(&kb);
            }
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            if let Some(idx) = self.selected_index {
                let mut jump_to: Option<usize> = None;
                if self.collisions.has_collision(idx) {
                    egui::Frame::group(ui.style())
                        .fill(egui::Color32::from_rgb(48, 24, 14))
                        .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(230, 140, 50)))
                        .corner_radius(egui::CornerRadius::same(6))
                        .inner_margin(egui::Margin::same(8))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new("⚠ Collision Detected")
                                        .color(egui::Color32::from_rgb(255, 200, 100))
                                        .strong(),
                                );
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.small_button("View All").clicked() {
                                        self.show_collisions = true;
                                    }
                                });
                            });
                            if let Some(ipa_list) = self.collisions.entry_ipa.get(&idx) {
                                for (ipa_val, others) in ipa_list {
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(
                                            egui::RichText::new(format!("IPA /{}/ collides with:", ipa_val))
                                                .small()
                                                .color(egui::Color32::from_rgb(255, 165, 140)),
                                        );
                                        for &other_idx in others {
                                            if let Some(other) = self.dict.lexicon.get(other_idx) {
                                                let lbl = format!("{} ({})", other.id, other.script);
                                                if ui.small_button(lbl).clicked() {
                                                    jump_to = Some(other_idx);
                                                }
                                            }
                                        }
                                    });
                                }
                            }
                            if let Some(gloss_list) = self.collisions.entry_gloss.get(&idx) {
                                for (gloss_val, others) in gloss_list {
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(
                                            egui::RichText::new(format!("Gloss \"{}\" collides with:", gloss_val))
                                                .small()
                                                .color(egui::Color32::from_rgb(255, 220, 130)),
                                        );
                                        for &other_idx in others {
                                            if let Some(other) = self.dict.lexicon.get(other_idx) {
                                                let lbl = format!("{} ({})", other.id, other.script);
                                                if ui.small_button(lbl).clicked() {
                                                    jump_to = Some(other_idx);
                                                }
                                            }
                                        }
                                    });
                                }
                            }
                        });
                    ui.add_space(6.0);
                }

                if let Some(target_idx) = jump_to {
                    self.selected_index = Some(target_idx);
                    self.list_panel.scroll_to_selected = true;
                } else {
                    if let Some(prev_entry) = self.dict.lexicon.get(idx).cloned() {
                        let prev_sel = self.selected_index;
                        let edited = if let Some(entry) = self.dict.lexicon.get_mut(idx) {
                            self.editor_panel.show(ui, entry, &mut self.vim)
                        } else {
                            false
                        };
                        if edited {
                            self.push_undo_action(UndoAction::EditEntry {
                                idx,
                                prev: prev_entry,
                                prev_sel,
                            });
                            self.dirty = true;
                            self.bump_revision();
                        }
                    } else {
                        ui.label("Select an entry or click '+ Add Word' to begin.");
                    }
                }
            } else {
                ui.centered_and_justified(|ui| {
                    ui.label("No word selected. Click '+ Add Word' to create your first entry.");
                });
            }
        });

        if self.show_collisions {
            let mut open = self.show_collisions;
            let mut jump_to: Option<usize> = None;
            egui::Window::new("Gloss & IPA Collisions")
                .open(&mut open)
                .default_width(520.0)
                .default_height(400.0)
                .show(ctx, |ui| {
                    if !self.collisions.has_any() {
                        ui.label(
                            egui::RichText::new("No IPA or Gloss collisions detected.")
                                .color(egui::Color32::from_rgb(120, 220, 140)),
                        );
                    } else {
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            if !self.collisions.ipa_groups.is_empty() {
                                ui.heading(
                                    egui::RichText::new(format!(
                                        "IPA Collisions ({})",
                                        self.collisions.ipa_groups.len()
                                    ))
                                    .color(egui::Color32::from_rgb(255, 145, 110)),
                                );
                                for (ipa_val, indices) in &self.collisions.ipa_groups {
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(
                                            egui::RichText::new(format!("/{}/", ipa_val))
                                                .monospace()
                                                .strong(),
                                        );
                                        for &idx in indices {
                                            if let Some(e) = self.dict.lexicon.get(idx) {
                                                let lbl = format!(
                                                    "{} {} ({})",
                                                    e.id,
                                                    e.script,
                                                    e.primary_gloss()
                                                );
                                                if ui.small_button(lbl).clicked() {
                                                    jump_to = Some(idx);
                                                }
                                            }
                                        }
                                    });
                                }
                                ui.add_space(8.0);
                            }

                            if !self.collisions.gloss_groups.is_empty() {
                                ui.heading(
                                    egui::RichText::new(format!(
                                        "Gloss Collisions ({})",
                                        self.collisions.gloss_groups.len()
                                    ))
                                    .color(egui::Color32::from_rgb(250, 200, 90)),
                                );
                                for (gloss_val, indices) in &self.collisions.gloss_groups {
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(
                                            egui::RichText::new(format!("\"{}\"", gloss_val))
                                                .strong(),
                                        );
                                        for &idx in indices {
                                            if let Some(e) = self.dict.lexicon.get(idx) {
                                                let lbl = format!("{} {} {}", e.id, e.script, e.ipa);
                                                if ui.small_button(lbl).clicked() {
                                                    jump_to = Some(idx);
                                                }
                                            }
                                        }
                                    });
                                }
                            }
                        });
                    }
                });
            self.show_collisions = open;
            if let Some(idx) = jump_to {
                self.selected_index = Some(idx);
                self.list_panel.scroll_to_selected = true;
            }
        }

        if self.show_llm_preview {
            let mut open = self.show_llm_preview;
            egui::Window::new("LLM Compact Prompt View")
                .open(&mut open)
                .default_width(600.0)
                .show(ctx, |ui| {
                    if ui.add(theme::primary_button("Copy to Clipboard")).clicked() {
                        ui.ctx().copy_text(self.llm_preview_text.clone());
                        self.status_message = "Copied LLM compact view to clipboard".to_string();
                    }
                    ui.separator();
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::multiline(&mut self.llm_preview_text)
                                .desired_width(f32::INFINITY)
                                .code_editor(),
                        );
                    });
                });
            self.show_llm_preview = open;
        }

        render_keybind_help_window(ctx, &mut self.vim.show_help);
    }
}
