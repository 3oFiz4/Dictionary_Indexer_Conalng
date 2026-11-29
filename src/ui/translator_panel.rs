use crate::models::{normalize_ipa, Dictionary, LexiconEntry};
use crate::ui::keybinds::{VimMode, VimNavState};
use crate::ui::script_preview::ScriptPreview;
use crate::ui::theme;
use eframe::egui;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone)]
pub struct AutocompleteCandidate {
    pub keyword: String,
    pub script: String,
    pub ipa: String,
    pub pos: String,
    pub gloss: String,
    pub score: u8,
}

#[derive(Debug, Clone)]
pub struct ResolvedToken {
    pub english: String,
    pub entry_idx: Option<usize>,
    pub script: String,
    pub ipa: String,
    pub lemma: String,
    pub gloss: String,
    pub pos: String,
    pub attach_prev: bool,
    pub attach_next: bool,
    pub moved_for_sov: bool,
}

#[derive(Debug, Clone, Default)]
pub struct TranslationOutput {
    pub script_text: String,
    pub ipa_text: String,
    pub lemma_text: String,
    pub gloss_line: String,
    pub tokens: Vec<ResolvedToken>,
    pub unmatched_words: Vec<String>,
}

#[derive(Debug, Clone)]
struct IndexedKeyword {
    keyword: String,
    script: String,
    ipa: String,
    pos: String,
    gloss: String,
}

#[derive(Debug, Default)]
struct KeywordIndex {
    revision: u64,
    built: bool,
    exact: HashMap<String, usize>,
    first_word: HashMap<String, usize>,
    keywords: Vec<IndexedKeyword>,
}

impl KeywordIndex {
    fn ensure_built(&mut self, dict: &Dictionary, revision: u64) {
        if self.built && self.revision == revision {
            return;
        }
        self.exact.clear();
        self.first_word.clear();
        self.keywords.clear();

        let mut seen_kw = HashSet::new();
        for (idx, entry) in dict.lexicon.iter().enumerate() {
            let pos = entry
                .senses
                .first()
                .map(|s| s.pos.clone())
                .unwrap_or_default();
            let gloss = entry.primary_gloss().to_string();

            for kw in extract_english_keywords(entry) {
                self.exact.entry(kw.clone()).or_insert(idx);
                if let Some(first) = kw.split_whitespace().next() {
                    self.first_word.entry(first.to_string()).or_insert(idx);
                }
                if seen_kw.insert((kw.clone(), idx)) {
                    self.keywords.push(IndexedKeyword {
                        keyword: kw,
                        script: entry.script.clone(),
                        ipa: entry.ipa.clone(),
                        pos: pos.clone(),
                        gloss: gloss.clone(),
                    });
                }
            }
        }
        self.revision = revision;
        self.built = true;
    }

    fn autocomplete(&self, prefix: &str, limit: usize) -> Vec<AutocompleteCandidate> {
        let q = prefix.trim().to_lowercase();
        if q.is_empty() {
            return Vec::new();
        }
        let mut results = Vec::new();
        for item in &self.keywords {
            let score = if item.keyword == q {
                0
            } else if item.keyword.starts_with(&q) {
                1
            } else if item.keyword.contains(&q) {
                2
            } else {
                continue;
            };
            results.push(AutocompleteCandidate {
                keyword: item.keyword.clone(),
                script: item.script.clone(),
                ipa: item.ipa.clone(),
                pos: item.pos.clone(),
                gloss: item.gloss.clone(),
                score,
            });
        }
        results.sort_by(|a, b| {
            a.score
                .cmp(&b.score)
                .then_with(|| a.keyword.len().cmp(&b.keyword.len()))
                .then_with(|| a.keyword.cmp(&b.keyword))
        });
        results.truncate(limit);
        results
    }
}

/// Right-side live English-to-Conlang translator with autocomplete and SOV/particle ordering.
pub struct TranslatorPanel {
    pub english_input: String,
    pub apply_sov: bool,
    pub attach_particles: bool,
    pub preview_font_size: f32,
    selected_suggestion: usize,
    script_preview: ScriptPreview,
    index: KeywordIndex,
    cached_output: TranslationOutput,
    cached_input: String,
    cached_sov: bool,
    cached_attach: bool,
    cached_out_rev: u64,
    output_valid: bool,
    cached_cands: Vec<AutocompleteCandidate>,
    cached_prefix: String,
    cached_cand_rev: u64,
    cand_valid: bool,
}

impl Default for TranslatorPanel {
    fn default() -> Self {
        Self {
            english_input: String::new(),
            apply_sov: true,
            attach_particles: true,
            preview_font_size: 40.0,
            selected_suggestion: 0,
            script_preview: ScriptPreview::default(),
            index: KeywordIndex::default(),
            cached_output: TranslationOutput::default(),
            cached_input: String::new(),
            cached_sov: true,
            cached_attach: true,
            cached_out_rev: 0,
            output_valid: false,
            cached_cands: Vec::new(),
            cached_prefix: String::new(),
            cached_cand_rev: 0,
            cand_valid: false,
        }
    }
}

/// Extracts clean lowercase English lookup keywords from a lexicon entry's senses.
pub fn extract_english_keywords(entry: &LexiconEntry) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();

    let mut push_kw = |raw: &str| {
        let cleaned = raw
            .trim()
            .trim_matches(|c: char| matches!(c, '(' | ')' | '"' | '\'' | ',' | '.'))
            .trim()
            .to_lowercase();
        if cleaned.is_empty() {
            return;
        }
        if seen.insert(cleaned.clone()) {
            out.push(cleaned.clone());
        }
        if let Some(no_q) = cleaned.strip_suffix('?') {
            let nq = no_q.trim().to_string();
            if !nq.is_empty() && seen.insert(nq.clone()) {
                out.push(nq);
            }
        }
    };

    for sense in &entry.senses {
        let gloss = sense.gloss.trim();
        if gloss.is_empty() {
            continue;
        }
        // Split out parenthetical portion if present: e.g. "1SG (I / me / my)"
        if let Some(open_idx) = gloss.find('(') {
            let before = &gloss[..open_idx];
            let inside = gloss[open_idx + 1..].trim_end_matches(')');
            // Strip "— null" style notes inside parens
            let inside_main = inside.split('—').next().unwrap_or(inside);
            for part in inside_main.split('/') {
                push_kw(part);
            }
            for part in before.split('/') {
                push_kw(part);
            }
        } else {
            for part in gloss.split('/') {
                push_kw(part);
            }
        }
    }

    out
}

fn is_post_particle(entry: &LexiconEntry) -> bool {
    entry.senses.iter().any(|s| {
        s.pos.eq_ignore_ascii_case("particle")
            && s.syntax
                .slot
                .as_deref()
                .map(|slot| slot.to_lowercase().contains("post-"))
                .unwrap_or(false)
    })
}

fn is_head_body_linker(entry: &LexiconEntry) -> bool {
    entry.script == "h"
        || entry.senses.iter().any(|s| {
            s.pos.eq_ignore_ascii_case("particle")
                && s.gloss.to_lowercase().contains("(of)")
        })
}

fn is_clause_final_particle(entry: &LexiconEntry) -> bool {
    entry.senses.iter().any(|s| {
        s.pos.eq_ignore_ascii_case("particle")
            && s.syntax
                .slot
                .as_deref()
                .map(|slot| slot.to_lowercase().contains("post-clause"))
                .unwrap_or(false)
    })
}

/// Finds the best matching lexicon entry for a single English word.
pub fn lookup_english_word(dict: &Dictionary, word: &str) -> Option<usize> {
    let q = word.trim().to_lowercase();
    if q.is_empty() {
        return None;
    }
    let q_no_q = q.strip_suffix('?').unwrap_or(&q);

    // Pass 1: exact keyword match
    for (idx, entry) in dict.lexicon.iter().enumerate() {
        let kws = extract_english_keywords(entry);
        if kws.iter().any(|k| k == &q || k == q_no_q) {
            return Some(idx);
        }
    }

    // Pass 2: multi-word keyword whose first word matches (e.g. "wake" -> "wake up")
    for (idx, entry) in dict.lexicon.iter().enumerate() {
        let kws = extract_english_keywords(entry);
        if kws
            .iter()
            .any(|k| k.split_whitespace().next() == Some(q_no_q))
        {
            return Some(idx);
        }
    }

    None
}

/// Returns ranked autocomplete candidates for the active English prefix.
pub fn autocomplete_candidates(
    dict: &Dictionary,
    prefix: &str,
    limit: usize,
) -> Vec<AutocompleteCandidate> {
    let q = prefix.trim().to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }

    let mut results = Vec::new();
    let mut seen = HashSet::new();

    for (idx, entry) in dict.lexicon.iter().enumerate() {
        let pos = entry
            .senses
            .first()
            .map(|s| s.pos.clone())
            .unwrap_or_default();
        let gloss = entry.primary_gloss().to_string();

        for kw in extract_english_keywords(entry) {
            let score = if kw == q {
                0
            } else if kw.starts_with(&q) {
                1
            } else if kw.contains(&q) {
                2
            } else {
                continue;
            };

            if seen.insert((kw.clone(), idx)) {
                results.push(AutocompleteCandidate {
                    keyword: kw,
                    script: entry.script.clone(),
                    ipa: entry.ipa.clone(),
                    pos: pos.clone(),
                    gloss: gloss.clone(),
                    score,
                });
            }
        }
    }

    results.sort_by(|a, b| {
        a.score
            .cmp(&b.score)
            .then_with(|| a.keyword.len().cmp(&b.keyword.len()))
            .then_with(|| a.keyword.cmp(&b.keyword))
    });
    results.truncate(limit);
    results
}

/// Translates an English word sequence into Rive, applying SOV and particle attachment rules.
pub fn translate_english(
    dict: &Dictionary,
    input: &str,
    apply_sov: bool,
    attach_particles: bool,
) -> TranslationOutput {
    let mut all_tokens: Vec<ResolvedToken> = Vec::new();
    let mut unmatched_words: Vec<String> = Vec::new();

    // Process each clause separated by sentence punctuation or newlines.
    for clause in input.split(|c| matches!(c, '.' | '!' | ';' | '\n')) {
        let raw_words: Vec<&str> = clause.split_whitespace().collect();
        if raw_words.is_empty() {
            continue;
        }

        let mut clause_tokens: Vec<ResolvedToken> = Vec::new();
        for raw in raw_words {
            let trimmed = raw.trim_matches(|c: char| matches!(c, ',' | ':' | '"'));
            if trimmed.is_empty() {
                continue;
            }
            if let Some(idx) = lookup_english_word(dict, trimmed) {
                let entry = &dict.lexicon[idx];
                let pos = entry
                    .senses
                    .first()
                    .map(|s| s.pos.clone())
                    .unwrap_or_default();
                let gloss_short = entry
                    .primary_gloss()
                    .split('/')
                    .next()
                    .unwrap_or(trimmed)
                    .trim()
                    .to_string();
                let ipa_clean = normalize_ipa(&entry.ipa);
                clause_tokens.push(ResolvedToken {
                    english: trimmed.to_string(),
                    entry_idx: Some(idx),
                    script: entry.script.clone(),
                    ipa: ipa_clean,
                    lemma: entry.lemma.clone(),
                    gloss: gloss_short,
                    pos,
                    attach_prev: attach_particles && is_post_particle(entry),
                    attach_next: attach_particles && is_head_body_linker(entry),
                    moved_for_sov: false,
                });
            } else {
                unmatched_words.push(trimmed.to_string());
                clause_tokens.push(ResolvedToken {
                    english: trimmed.to_string(),
                    entry_idx: None,
                    script: format!("[{}]", trimmed),
                    ipa: format!("[{}]", trimmed),
                    lemma: format!("[{}]", trimmed),
                    gloss: trimmed.to_string(),
                    pos: "unknown".to_string(),
                    attach_prev: false,
                    attach_next: false,
                    moved_for_sov: false,
                });
            }
        }

        // Apply SOV ordering: if there is a verb followed by non-clause-final object/complement
        // tokens, move the verb (+ any immediately attached post-verb particles) to clause end
        // (before any clause-final particle like tʌ/).
        if apply_sov && clause_tokens.len() >= 2 {
            if let Some(v_pos) = clause_tokens
                .iter()
                .position(|t| t.pos.eq_ignore_ascii_case("verb"))
            {
                // Include any post-verb particles attached right after the verb
                let mut v_end = v_pos + 1;
                while v_end < clause_tokens.len() && clause_tokens[v_end].attach_prev {
                    if let Some(eidx) = clause_tokens[v_end].entry_idx {
                        if is_clause_final_particle(&dict.lexicon[eidx]) {
                            break;
                        }
                    }
                    v_end += 1;
                }

                // Determine where clause-final particles start at the end
                let mut insert_at = clause_tokens.len();
                while insert_at > v_end {
                    let is_final = clause_tokens[insert_at - 1]
                        .entry_idx
                        .map(|eidx| is_clause_final_particle(&dict.lexicon[eidx]))
                        .unwrap_or(false);
                    if is_final {
                        insert_at -= 1;
                    } else {
                        break;
                    }
                }

                // Only reorder if there are tokens between the verb group and insert_at
                if v_end < insert_at {
                    let mut verb_group: Vec<ResolvedToken> =
                        clause_tokens.drain(v_pos..v_end).collect();
                    for t in &mut verb_group {
                        t.moved_for_sov = true;
                    }
                    let new_insert = insert_at - verb_group.len();
                    for (offset, tok) in verb_group.into_iter().enumerate() {
                        clause_tokens.insert(new_insert + offset, tok);
                    }
                }
            }
        }

        all_tokens.extend(clause_tokens);
    }

    // Join tokens respecting particle attachment (`attach_prev` / `attach_next`)
    let mut script_out = String::new();
    let mut ipa_out = String::new();
    let mut lemma_out = String::new();
    let mut gloss_out = String::new();

    for (i, tok) in all_tokens.iter().enumerate() {
        let prev_attaches_next = i > 0 && all_tokens[i - 1].attach_next;
        let attached = i > 0 && (tok.attach_prev || prev_attaches_next);

        if i > 0 {
            if !attached {
                if !script_out.is_empty() && !tok.script.is_empty() {
                    script_out.push(' ');
                }
                if !ipa_out.is_empty() && !tok.ipa.is_empty() {
                    ipa_out.push(' ');
                }
                if !lemma_out.is_empty() && !tok.lemma.is_empty() {
                    lemma_out.push(' ');
                }
                if !gloss_out.is_empty() && !tok.gloss.is_empty() {
                    gloss_out.push(' ');
                }
            } else if !gloss_out.is_empty() && !tok.gloss.is_empty() {
                gloss_out.push('-');
            }
        }

        script_out.push_str(&tok.script);
        ipa_out.push_str(&tok.ipa);
        lemma_out.push_str(&tok.lemma);
        gloss_out.push_str(&tok.gloss);
    }

    let ipa_formatted = if ipa_out.is_empty() {
        String::new()
    } else {
        format!("/{}/", ipa_out)
    };

    TranslationOutput {
        script_text: script_out,
        ipa_text: ipa_formatted,
        lemma_text: lemma_out,
        gloss_line: gloss_out,
        tokens: all_tokens,
        unmatched_words,
    }
}

/// Extracts the active trailing word being typed (returns `None` if input ends with whitespace).
fn active_trailing_word(input: &str) -> Option<(usize, &str)> {
    if input.is_empty() || input.ends_with(char::is_whitespace) {
        return None;
    }
    let start = input
        .rfind(char::is_whitespace)
        .map(|i| i + 1)
        .unwrap_or(0);
    let word = &input[start..];
    if word.is_empty() {
        None
    } else {
        Some((start, word))
    }
}

impl TranslatorPanel {
    /// Renders the right-hand live English-to-Conlang translator panel.
    /// Returns `Some(entry_idx)` if the user clicked a token chip to jump to that lexicon entry.
    pub fn show(
        &mut self,
        ctx: &egui::Context,
        dict: &Dictionary,
        lexicon_revision: u64,
        vim: &mut VimNavState,
    ) -> Option<usize> {
        let mut jump_to_entry: Option<usize> = None;
        self.index.ensure_built(dict, lexicon_revision);

        egui::SidePanel::right("translator_panel")
            .resizable(true)
            .default_width(380.0)
            .min_width(300.0)
            .frame(
                egui::Frame::side_top_panel(&ctx.style())
                    .fill(theme::BG_SURFACE)
                    .stroke(egui::Stroke::new(1.0, theme::BORDER_SUBTLE))
                    .inner_margin(egui::Margin::same(10)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.heading(
                        egui::RichText::new("Live Translator").color(theme::ACCENT_WHITE),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("Clear").clicked() {
                            self.english_input.clear();
                            self.selected_suggestion = 0;
                        }
                    });
                });
                ui.label(
                    egui::RichText::new(
                        "Type English words -> live Rive conversion with SOV order & autocomplete.",
                    )
                    .small()
                    .color(theme::TEXT_MUTED),
                );
                ui.separator();

                // Grammar order toggles
                ui.horizontal(|ui| {
                    ui.checkbox(&mut self.apply_sov, "SOV Order")
                        .on_hover_text("Automatically reorders Subject-Verb-Object clauses to Subject-Object-Verb.");
                    ui.checkbox(&mut self.attach_particles, "Attach Particles")
                        .on_hover_text("Attaches post-noun/post-verb case & plurality particles directly to their host word.");
                });

                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new("English Input (Tab to autocomplete):")
                        .small()
                        .strong(),
                );

                // Compute cached autocomplete candidates for the active trailing word
                let active_word = active_trailing_word(&self.english_input)
                    .map(|(start, w)| (start, w.to_string()));
                let active_prefix = active_word
                    .as_ref()
                    .map(|(_, w)| w.as_str())
                    .unwrap_or("");
                if !self.cand_valid
                    || self.cached_cand_rev != lexicon_revision
                    || self.cached_prefix != active_prefix
                {
                    self.cached_cands = self.index.autocomplete(active_prefix, 8);
                    self.cached_prefix = active_prefix.to_string();
                    self.cached_cand_rev = lexicon_revision;
                    self.cand_valid = true;
                }
                let candidates = self.cached_cands.clone();

                if !candidates.is_empty() && self.selected_suggestion >= candidates.len() {
                    self.selected_suggestion = 0;
                }

                // Handle Tab / Up / Down before TextEdit consumes them when suggestions are visible
                let mut accept_completion = false;
                if !candidates.is_empty() {
                    let tab_pressed = ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Tab));
                    let down_pressed = ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown));
                    let up_pressed = ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp));

                    if tab_pressed {
                        accept_completion = true;
                    } else if down_pressed {
                        self.selected_suggestion = (self.selected_suggestion + 1) % candidates.len();
                    } else if up_pressed {
                        self.selected_suggestion = if self.selected_suggestion == 0 {
                            candidates.len() - 1
                        } else {
                            self.selected_suggestion - 1
                        };
                    }
                }

                let input_id = egui::Id::new("translator_english_input");
                let resp = ui.add(
                    egui::TextEdit::multiline(&mut self.english_input)
                        .id(input_id)
                        .desired_rows(2)
                        .desired_width(f32::INFINITY)
                        .hint_text("e.g. I see this / who give / you eat..."),
                );

                if resp.gained_focus() || resp.has_focus() {
                    vim.mode = VimMode::Insert;
                }

                if accept_completion {
                    if let (Some((start, _)), Some(cand)) =
                        (&active_word, candidates.get(self.selected_suggestion))
                    {
                        self.english_input.truncate(*start);
                        self.english_input.push_str(&cand.keyword);
                        self.english_input.push(' ');
                        self.selected_suggestion = 0;
                        resp.request_focus();
                    }
                }

                // Autocomplete dropdown
                if !candidates.is_empty() {
                    ui.add_space(2.0);
                    egui::Frame::group(ui.style())
                        .fill(theme::BG_ELEVATED)
                        .stroke(egui::Stroke::new(1.0, theme::BORDER_STRONG))
                        .corner_radius(egui::CornerRadius::same(4))
                        .inner_margin(egui::Margin::same(4))
                        .show(ui, |ui| {
                            ui.label(
                                egui::RichText::new("Autocomplete (↑/↓, Tab or click):")
                                    .small()
                                    .color(theme::TEXT_MUTED),
                            );
                            for (i, cand) in candidates.iter().enumerate() {
                                let is_sel = i == self.selected_suggestion;
                                let row_text = format!(
                                    "{}  →  {}  {}  [{}]",
                                    cand.keyword, cand.script, cand.ipa, cand.pos
                                );
                                if ui
                                    .selectable_label(is_sel, row_text)
                                    .on_hover_text(&cand.gloss)
                                    .clicked()
                                {
                                    if let Some((start, _)) = &active_word {
                                        self.english_input.truncate(*start);
                                        self.english_input.push_str(&cand.keyword);
                                        self.english_input.push(' ');
                                        self.selected_suggestion = 0;
                                        resp.request_focus();
                                    }
                                }
                            }
                        });
                }

                ui.add_space(6.0);
                if !self.output_valid
                    || self.cached_out_rev != lexicon_revision
                    || self.cached_input != self.english_input
                    || self.cached_sov != self.apply_sov
                    || self.cached_attach != self.attach_particles
                {
                    self.cached_output = translate_english(
                        dict,
                        &self.english_input,
                        self.apply_sov,
                        self.attach_particles,
                    );
                    self.cached_input = self.english_input.clone();
                    self.cached_sov = self.apply_sov;
                    self.cached_attach = self.attach_particles;
                    self.cached_out_rev = lexicon_revision;
                    self.output_valid = true;
                }
                let result = &self.cached_output;

                // LIVE RavenScript Previewer
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Live RavenScript Preview").strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add(
                            egui::Slider::new(&mut self.preview_font_size, 22.0..=72.0)
                                .show_value(false),
                        );
                    });
                });

                let avail_w = ui.available_width().max(200.0);
                self.script_preview.show_with_size(
                    ui,
                    &result.ipa_text,
                    avail_w,
                    82.0,
                    self.preview_font_size,
                    "Type English words above to preview RavenScript live...",
                );

                ui.add_space(6.0);

                // Live text outputs
                theme::card_frame(ui.style()).show(ui, |ui| {
                    egui::Grid::new("translator_output_grid")
                        .num_columns(3)
                        .spacing([8.0, 4.0])
                        .show(ui, |ui| {
                            ui.label(egui::RichText::new("Script:").color(theme::TEXT_MUTED));
                            ui.label(
                                egui::RichText::new(if result.script_text.is_empty() {
                                    "—"
                                } else {
                                    &result.script_text
                                })
                                .strong()
                                .color(theme::ACCENT_WHITE),
                            );
                            if ui.small_button("Copy").clicked() && !result.script_text.is_empty() {
                                ui.ctx().copy_text(result.script_text.clone());
                            }
                            ui.end_row();

                            ui.label(egui::RichText::new("IPA:").color(theme::TEXT_MUTED));
                            ui.label(
                                egui::RichText::new(if result.ipa_text.is_empty() {
                                    "—"
                                } else {
                                    &result.ipa_text
                                })
                                .monospace(),
                            );
                            if ui.small_button("Copy").clicked() && !result.ipa_text.is_empty() {
                                ui.ctx().copy_text(result.ipa_text.clone());
                            }
                            ui.end_row();

                            ui.label(egui::RichText::new("Keybind:").color(theme::TEXT_MUTED));
                            ui.label(
                                egui::RichText::new(if result.lemma_text.is_empty() {
                                    "—"
                                } else {
                                    &result.lemma_text
                                })
                                .monospace()
                                .color(theme::TEXT_MUTED),
                            );
                            if ui.small_button("Copy").clicked() && !result.lemma_text.is_empty() {
                                ui.ctx().copy_text(result.lemma_text.clone());
                            }
                            ui.end_row();

                            ui.label(egui::RichText::new("Gloss:").color(theme::TEXT_MUTED));
                            ui.label(
                                egui::RichText::new(if result.gloss_line.is_empty() {
                                    "—"
                                } else {
                                    &result.gloss_line
                                })
                                .small(),
                            );
                            if ui.small_button("Copy").clicked() && !result.gloss_line.is_empty() {
                                ui.ctx().copy_text(result.gloss_line.clone());
                            }
                            ui.end_row();
                        });
                });

                // Token breakdown (in output order)
                if !result.tokens.is_empty() {
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new("Order Breakdown (click to inspect entry):")
                            .small()
                            .color(theme::TEXT_MUTED),
                    );
                    egui::ScrollArea::vertical().max_height(150.0).show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            for tok in &result.tokens {
                                let (bg, border, text_col) = if tok.entry_idx.is_none() {
                                    (
                                        egui::Color32::from_rgb(70, 30, 30),
                                        egui::Color32::from_rgb(200, 90, 90),
                                        egui::Color32::from_rgb(255, 200, 200),
                                    )
                                } else if tok.moved_for_sov {
                                    (
                                        egui::Color32::from_rgb(28, 48, 72),
                                        egui::Color32::from_rgb(90, 160, 230),
                                        theme::TEXT_PRIMARY,
                                    )
                                } else {
                                    (
                                        theme::BG_ELEVATED,
                                        theme::BORDER_STRONG,
                                        theme::TEXT_PRIMARY,
                                    )
                                };

                                let label = if tok.moved_for_sov {
                                    format!("{} → {} (SOV)", tok.english, tok.script)
                                } else if tok.entry_idx.is_some() {
                                    format!("{} → {}", tok.english, tok.script)
                                } else {
                                    format!("{} (?)", tok.english)
                                };

                                let btn = egui::Button::new(
                                    egui::RichText::new(label).small().color(text_col),
                                )
                                .fill(bg)
                                .stroke(egui::Stroke::new(1.0, border));

                                let r = ui.add(btn).on_hover_text(format!(
                                    "POS: {} | IPA: /{} / | Gloss: {}",
                                    tok.pos, tok.ipa, tok.gloss
                                ));
                                if r.clicked() {
                                    if let Some(idx) = tok.entry_idx {
                                        jump_to_entry = Some(idx);
                                    }
                                }
                            }
                        });
                    });
                }

                if !result.unmatched_words.is_empty() {
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new(format!(
                            "Unmatched words: {}",
                            result.unmatched_words.join(", ")
                        ))
                        .small()
                        .color(egui::Color32::from_rgb(235, 165, 80)),
                    );
                }
            });

        jump_to_entry
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::LexiconEntry;

    fn sample_dict() -> Dictionary {
        let mut d = Dictionary::new("Rive");

        let mut i_pron = LexiconEntry::new_blank("lex_0004");
        i_pron.lemma = "wv|_a\\".into();
        i_pron.script = "ʋʌ\\".into();
        i_pron.ipa = "/ʋʌ\\/".into();
        i_pron.senses[0].pos = "pronoun".into();
        i_pron.senses[0].gloss = "1SG (I / me)".into();
        d.add_entry(i_pron);

        let mut this_dem = LexiconEntry::new_blank("lex_0016");
        this_dem.lemma = "z=".into();
        this_dem.script = "zɪ".into();
        this_dem.ipa = "/zɪ/".into();
        this_dem.senses[0].pos = "demonstrative".into();
        this_dem.senses[0].gloss = "this".into();
        d.add_entry(this_dem);

        let mut see_v = LexiconEntry::new_blank("lex_0087");
        see_v.lemma = "mi".into();
        see_v.script = "mi".into();
        see_v.ipa = "/mi/".into();
        see_v.senses[0].pos = "verb".into();
        see_v.senses[0].gloss = "see / look".into();
        d.add_entry(see_v);

        let mut pl = LexiconEntry::new_blank("lex_0051");
        pl.lemma = "r=".into();
        pl.script = "rɪ".into();
        pl.ipa = "/rɪ/".into();
        pl.senses[0].pos = "particle".into();
        pl.senses[0].gloss = "PL (plural)".into();
        pl.senses[0].syntax.slot = Some("post-noun".into());
        d.add_entry(pl);

        d
    }

    #[test]
    fn test_sov_and_particle_attachment() {
        let d = sample_dict();
        let out = translate_english(&d, "I see this", true, true);
        assert_eq!(out.script_text, "ʋʌ\\ zɪ mi");
        assert_eq!(out.ipa_text, "/ʋʌ\\ zɪ mi/");

        let out_pl = translate_english(&d, "I plural see this", true, true);
        assert_eq!(out_pl.script_text, "ʋʌ\\rɪ zɪ mi");
    }

    #[test]
    fn test_autocomplete_ranks_prefix() {
        let d = sample_dict();
        let cands = autocomplete_candidates(&d, "se", 5);
        assert!(!cands.is_empty());
        assert_eq!(cands[0].keyword, "see");
    }
}
