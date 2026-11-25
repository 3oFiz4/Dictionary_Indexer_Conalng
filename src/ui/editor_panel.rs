use crate::models::{Example, LexiconEntry, Sense};
use crate::phonology::{ipa_to_ravenscript, lemma_to_ipa_formatted};
use crate::ui::keybinds::{handle_text_edit_vim, ActiveArea, EditorTarget, VimMode, VimNavState};
use crate::ui::script_preview::ScriptPreview;
use crate::ui::theme;
use crate::ui::tooltips::{
    label_with_tooltip, FieldDoc, ENTRY_COMPONENTS, ENTRY_ID, ENTRY_IPA, ENTRY_LEMMA,
    ENTRY_SCRIPT, ENTRY_TAGS, ETYMOLOGY_DERIVED_FROM, ETYMOLOGY_NOTES, ETYMOLOGY_ORIGIN,
    EXAMPLE_CONLANG, EXAMPLE_GLOSS_LINE, EXAMPLE_IPA, EXAMPLE_TRANSLATION, SENSE_DEFINITION,
    SENSE_DOMAIN, SENSE_EXAMPLES, SENSE_GLOSS, SENSE_POS, SENSE_REGISTER, SYNTAX_CAN_MODIFY,
    SYNTAX_CLASSIFIER, SYNTAX_FRAME, SYNTAX_PATTERN, SYNTAX_SLOT, SYNTAX_TRANSITIVITY,
};
use eframe::egui;

pub const POS_OPTIONS: &[&str] = &[
    "noun",
    "verb",
    "particle",
    "classifier",
    "modifier",
    "adverb",
    "pronoun",
    "other",
];

pub const ORIGIN_OPTIONS: &[&str] = &["a_priori", "a_posteriori", "compound", "loan"];

/// Main editor panel for viewing and editing a single `LexiconEntry`.
#[derive(Default)]
pub struct EntryEditorPanel {
    script_preview: ScriptPreview,
    pub edit_raw_script: bool,
    large_script_preview: bool,
    pub scroll_to_target: bool,
}

impl EntryEditorPanel {
    fn core_header_id() -> egui::Id {
        egui::Id::new("editor_core_identity_hdr")
    }

    fn etym_header_id() -> egui::Id {
        egui::Id::new("editor_etymology_hdr")
    }

    fn sense_header_id(idx: usize) -> egui::Id {
        egui::Id::new(("editor_sense_hdr", idx))
    }

    pub fn toggle_core(ctx: &egui::Context) {
        let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(
            ctx,
            Self::core_header_id(),
            true,
        );
        state.set_open(!state.is_open());
        state.store(ctx);
    }

    pub fn toggle_etymology(ctx: &egui::Context) {
        let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(
            ctx,
            Self::etym_header_id(),
            false,
        );
        state.set_open(!state.is_open());
        state.store(ctx);
    }

    pub fn toggle_sense(ctx: &egui::Context, idx: usize) {
        let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(
            ctx,
            Self::sense_header_id(idx),
            true,
        );
        state.set_open(!state.is_open());
        state.store(ctx);
    }

    /// Returns the ordered list of currently visible key targets in the editor.
    pub fn visible_targets(ctx: &egui::Context, entry: &LexiconEntry) -> Vec<EditorTarget> {
        let mut out = Vec::new();
        let core_open = egui::collapsing_header::CollapsingState::load_with_default_open(
            ctx,
            Self::core_header_id(),
            true,
        )
        .is_open();
        if core_open {
            out.extend([
                EditorTarget::CoreId,
                EditorTarget::CoreLemma,
                EditorTarget::CoreScript,
                EditorTarget::CoreIpa,
                EditorTarget::CoreComponents,
                EditorTarget::CoreTags,
            ]);
        }

        for (s_idx, sense) in entry.senses.iter().enumerate() {
            let s_open = egui::collapsing_header::CollapsingState::load_with_default_open(
                ctx,
                Self::sense_header_id(s_idx),
                true,
            )
            .is_open();
            if s_open {
                out.extend([
                    EditorTarget::SensePos(s_idx),
                    EditorTarget::SenseGloss(s_idx),
                    EditorTarget::SenseDefinition(s_idx),
                    EditorTarget::SenseDomain(s_idx),
                    EditorTarget::SenseRegister(s_idx),
                    EditorTarget::SyntaxFrame(s_idx),
                    EditorTarget::SyntaxTransitivity(s_idx),
                    EditorTarget::SyntaxSlot(s_idx),
                    EditorTarget::SyntaxPattern(s_idx),
                    EditorTarget::SyntaxClassifier(s_idx),
                    EditorTarget::SyntaxCanModify(s_idx),
                ]);
                for ex_idx in 0..sense.examples.len() {
                    out.extend([
                        EditorTarget::ExampleConlang(s_idx, ex_idx),
                        EditorTarget::ExampleIpa(s_idx, ex_idx),
                        EditorTarget::ExampleGlossLine(s_idx, ex_idx),
                        EditorTarget::ExampleTranslation(s_idx, ex_idx),
                    ]);
                }
            }
        }

        let etym_open = egui::collapsing_header::CollapsingState::load_with_default_open(
            ctx,
            Self::etym_header_id(),
            false,
        )
        .is_open();
        if etym_open {
            out.extend([
                EditorTarget::EtymOrigin,
                EditorTarget::EtymDerivedFrom,
                EditorTarget::EtymNotes,
            ]);
        }

        out
    }

    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        entry: &mut LexiconEntry,
        vim: &mut VimNavState,
    ) -> bool {
        let mut changed = false;
        let targets = Self::visible_targets(ui.ctx(), entry);
        if !targets.is_empty() {
            vim.editor_cursor = vim.editor_cursor.min(targets.len() - 1);
        } else {
            vim.editor_cursor = 0;
        }
        let active_target = if vim.area == ActiveArea::Editor {
            targets.get(vim.editor_cursor).copied()
        } else {
            None
        };
        let do_scroll = std::mem::take(&mut self.scroll_to_target);

        let mut ctx_info = EditorRenderCtx {
            entry_id: entry.id.clone(),
            targets: &targets,
            active_target,
            do_scroll,
            vim,
        };

        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.heading(
                    egui::RichText::new(format!(
                        "Entry: {} ({})",
                        if entry.lemma.is_empty() { "New Word" } else { &entry.lemma },
                        entry.id
                    ))
                    .color(theme::ACCENT_WHITE),
                );
                if ctx_info.vim.area == ActiveArea::Editor {
                    ui.label(egui::RichText::new("●").small().color(theme::ACCENT_WHITE));
                }
            });
            ui.separator();

            changed |= self.render_core_fields(ui, entry, &mut ctx_info);
            ui.add_space(8.0);
            changed |= Self::render_senses(ui, &mut entry.senses, &mut ctx_info);
            ui.add_space(8.0);
            changed |= Self::render_etymology(ui, entry, &mut ctx_info);
        });

        changed
    }

    fn render_core_fields(
        &mut self,
        ui: &mut egui::Ui,
        entry: &mut LexiconEntry,
        rc: &mut EditorRenderCtx<'_>,
    ) -> bool {
        let mut changed = false;

        let state = egui::collapsing_header::CollapsingState::load_with_default_open(
            ui.ctx(),
            Self::core_header_id(),
            true,
        );
        state
            .show_header(ui, |ui| {
                ui.strong("Core Identity");
            })
            .body(|ui| {
                egui::Grid::new("core_fields_grid")
                    .num_columns(2)
                    .spacing([12.0, 6.0])
                    .show(ui, |ui| {
                        render_key_label(ui, "ID:", &ENTRY_ID, EditorTarget::CoreId, rc);
                        wrap_value_slot(ui, rc.is_value_selected(EditorTarget::CoreId), |ui| {
                            ui.label(&entry.id);
                        });
                        ui.end_row();

                        render_key_label(ui, "Lemma:", &ENTRY_LEMMA, EditorTarget::CoreLemma, rc);
                        changed |= wrap_value_slot(ui, rc.is_value_selected(EditorTarget::CoreLemma), |ui| {
                            let resp = ui.text_edit_singleline(&mut entry.lemma);
                            let mut c = handle_text_edit_hook(ui, &resp, &mut entry.lemma, EditorTarget::CoreLemma, rc);
                            c |= resp.changed();
                            if c {
                                entry.ipa = lemma_to_ipa_formatted(&entry.lemma);
                                entry.script = ipa_to_ravenscript(&entry.ipa);
                            }
                            c
                        });
                        ui.end_row();

                        render_key_label(ui, "Script:", &ENTRY_SCRIPT, EditorTarget::CoreScript, rc);
                        wrap_value_slot(ui, rc.is_value_selected(EditorTarget::CoreScript), |ui| {
                            ui.vertical(|ui| {
                                ui.horizontal(|ui| {
                                    let base_w = ui.spacing().text_edit_width;
                                    let (preview_w, preview_h, preview_font) =
                                        if self.large_script_preview {
                                            let w = (base_w * 1.8).min(
                                                (ui.available_width() - 105.0).max(base_w),
                                            );
                                            (w, 156.0, 84.0)
                                        } else {
                                            (base_w, ui.spacing().interact_size.y.max(26.0), 24.0)
                                        };

                                    if !self.edit_raw_script {
                                        self.script_preview.show_with_size(
                                            ui,
                                            &entry.script,
                                            preview_w,
                                            preview_h,
                                            preview_font,
                                            "No script yet",
                                        );
                                    } else {
                                        let resp = ui.add(
                                            egui::TextEdit::singleline(&mut entry.script).font(
                                                egui::FontId::new(
                                                    18.0,
                                                    egui::FontFamily::Name("RavenScript".into()),
                                                ),
                                            ),
                                        );
                                        changed |= handle_text_edit_hook(
                                            ui,
                                            &resp,
                                            &mut entry.script,
                                            EditorTarget::CoreScript,
                                            rc,
                                        );
                                        changed |= resp.changed();
                                    }
                                    ui.toggle_value(&mut self.edit_raw_script, "Edit Raw")
                                        .on_hover_text("Toggle raw text editing for Script");
                                    ui.toggle_value(&mut self.large_script_preview, "2x")
                                        .on_hover_text(
                                            "Toggle large script preview (2x LIVE preview size)",
                                        );
                                });

                                if self.edit_raw_script && self.large_script_preview {
                                    let w = (ui.spacing().text_edit_width * 1.8)
                                        .min(ui.available_width().max(ui.spacing().text_edit_width));
                                    self.script_preview.show_with_size(
                                        ui,
                                        &entry.script,
                                        w,
                                        156.0,
                                        84.0,
                                        "No script yet",
                                    );
                                }
                            });
                        });
                        ui.end_row();

                        render_key_label(ui, "IPA:", &ENTRY_IPA, EditorTarget::CoreIpa, rc);
                        changed |= wrap_value_slot(ui, rc.is_value_selected(EditorTarget::CoreIpa), |ui| {
                            let resp = ui.text_edit_singleline(&mut entry.ipa);
                            let mut c = handle_text_edit_hook(ui, &resp, &mut entry.ipa, EditorTarget::CoreIpa, rc);
                            c |= resp.changed();
                            if c {
                                entry.script = ipa_to_ravenscript(&entry.ipa);
                            }
                            c
                        });
                        ui.end_row();

                        render_key_label(
                            ui,
                            "Components (comma IDs):",
                            &ENTRY_COMPONENTS,
                            EditorTarget::CoreComponents,
                            rc,
                        );
                        changed |= wrap_value_slot(ui, rc.is_value_selected(EditorTarget::CoreComponents), |ui| {
                            Self::comma_list_edit(
                                ui,
                                "core_components",
                                &mut entry.components,
                                EditorTarget::CoreComponents,
                                rc,
                            )
                        });
                        ui.end_row();

                        render_key_label(
                            ui,
                            "Tags (comma-separated):",
                            &ENTRY_TAGS,
                            EditorTarget::CoreTags,
                            rc,
                        );
                        changed |= wrap_value_slot(ui, rc.is_value_selected(EditorTarget::CoreTags), |ui| {
                            Self::comma_list_edit(
                                ui,
                                "core_tags",
                                &mut entry.tags,
                                EditorTarget::CoreTags,
                                rc,
                            )
                        });
                        ui.end_row();
                    });
            });

        changed
    }

    fn render_senses(
        ui: &mut egui::Ui,
        senses: &mut Vec<Sense>,
        rc: &mut EditorRenderCtx<'_>,
    ) -> bool {
        let mut changed = false;

        ui.horizontal(|ui| {
            ui.heading(egui::RichText::new("Senses").color(theme::ACCENT_WHITE));
            if ui.add(theme::primary_button("+ Add Sense")).clicked() {
                senses.push(Sense::new_blank());
                changed = true;
            }
        });

        let mut remove_idx: Option<usize> = None;

        for (idx, sense) in senses.iter_mut().enumerate() {
            ui.push_id(idx, |ui| {
                theme::card_frame(ui.style()).show(ui, |ui| {
                    let state = egui::collapsing_header::CollapsingState::load_with_default_open(
                        ui.ctx(),
                        Self::sense_header_id(idx),
                        true,
                    );
                    state
                        .show_header(ui, |ui| {
                            ui.strong(format!("Sense #{}", idx + 1));
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.small_button("Remove Sense").clicked() {
                                        remove_idx = Some(idx);
                                    }
                                },
                            );
                        })
                        .body(|ui| {
                            egui::Grid::new(format!("sense_grid_{}", idx))
                                .num_columns(2)
                                .spacing([12.0, 6.0])
                                .show(ui, |ui| {
                                    let pos_t = EditorTarget::SensePos(idx);
                                    render_key_label(ui, "POS:", &SENSE_POS, pos_t, rc);
                                    wrap_value_slot(ui, rc.is_value_selected(pos_t), |ui| {
                                        egui::ComboBox::from_id_salt(format!("pos_combo_{}", idx))
                                            .selected_text(&sense.pos)
                                            .show_ui(ui, |ui| {
                                                for &pos in POS_OPTIONS {
                                                    if ui
                                                        .selectable_value(
                                                            &mut sense.pos,
                                                            pos.to_string(),
                                                            pos,
                                                        )
                                                        .changed()
                                                    {
                                                        changed = true;
                                                    }
                                                }
                                            });
                                    });
                                    ui.end_row();

                                    let gloss_t = EditorTarget::SenseGloss(idx);
                                    render_key_label(ui, "Gloss:", &SENSE_GLOSS, gloss_t, rc);
                                    changed |= wrap_value_slot(ui, rc.is_value_selected(gloss_t), |ui| {
                                        let resp = ui.text_edit_singleline(&mut sense.gloss);
                                        handle_text_edit_hook(ui, &resp, &mut sense.gloss, gloss_t, rc)
                                            | resp.changed()
                                    });
                                    ui.end_row();

                                    let def_t = EditorTarget::SenseDefinition(idx);
                                    render_key_label(ui, "Definition:", &SENSE_DEFINITION, def_t, rc);
                                    changed |= wrap_value_slot(ui, rc.is_value_selected(def_t), |ui| {
                                        let resp = ui.text_edit_multiline(&mut sense.definition);
                                        handle_text_edit_hook(
                                            ui,
                                            &resp,
                                            &mut sense.definition,
                                            def_t,
                                            rc,
                                        ) | resp.changed()
                                    });
                                    ui.end_row();

                                    let dom_t = EditorTarget::SenseDomain(idx);
                                    render_key_label(ui, "Domain:", &SENSE_DOMAIN, dom_t, rc);
                                    changed |= wrap_value_slot(ui, rc.is_value_selected(dom_t), |ui| {
                                        let resp = ui.text_edit_singleline(&mut sense.domain);
                                        handle_text_edit_hook(ui, &resp, &mut sense.domain, dom_t, rc)
                                            | resp.changed()
                                    });
                                    ui.end_row();

                                    let reg_t = EditorTarget::SenseRegister(idx);
                                    render_key_label(ui, "Register:", &SENSE_REGISTER, reg_t, rc);
                                    changed |= wrap_value_slot(ui, rc.is_value_selected(reg_t), |ui| {
                                        let resp = ui.text_edit_singleline(&mut sense.register);
                                        handle_text_edit_hook(ui, &resp, &mut sense.register, reg_t, rc)
                                            | resp.changed()
                                    });
                                    ui.end_row();
                                });

                            changed |= Self::render_syntax(ui, idx, sense, rc);
                            changed |= Self::render_examples(ui, idx, &mut sense.examples, rc);
                        });
                });
            });
            ui.add_space(4.0);
        }

        if let Some(idx) = remove_idx {
            senses.remove(idx);
            changed = true;
        }

        changed
    }

    fn render_syntax(
        ui: &mut egui::Ui,
        sense_idx: usize,
        sense: &mut Sense,
        rc: &mut EditorRenderCtx<'_>,
    ) -> bool {
        let mut changed = false;

        egui::CollapsingHeader::new("Syntax / Lego Combinatorics")
            .id_salt(format!("syntax_hdr_{}", sense_idx))
            .default_open(true)
            .show(ui, |ui| {
                egui::Grid::new(format!("syntax_grid_{}", sense_idx))
                    .num_columns(2)
                    .spacing([12.0, 6.0])
                    .show(ui, |ui| {
                        changed |= Self::opt_text_row(
                            ui,
                            "Frame (e.g. SUBJ V OBJ):",
                            &SYNTAX_FRAME,
                            EditorTarget::SyntaxFrame(sense_idx),
                            &mut sense.syntax.frame,
                            rc,
                        );
                        changed |= Self::opt_text_row(
                            ui,
                            "Transitivity:",
                            &SYNTAX_TRANSITIVITY,
                            EditorTarget::SyntaxTransitivity(sense_idx),
                            &mut sense.syntax.transitivity,
                            rc,
                        );
                        changed |= Self::opt_text_row(
                            ui,
                            "Slot (e.g. post-verb):",
                            &SYNTAX_SLOT,
                            EditorTarget::SyntaxSlot(sense_idx),
                            &mut sense.syntax.slot,
                            rc,
                        );
                        changed |= Self::opt_text_row(
                            ui,
                            "Pattern (e.g. V + ta):",
                            &SYNTAX_PATTERN,
                            EditorTarget::SyntaxPattern(sense_idx),
                            &mut sense.syntax.pattern,
                            rc,
                        );
                        changed |= Self::opt_text_row(
                            ui,
                            "Classifier ID:",
                            &SYNTAX_CLASSIFIER,
                            EditorTarget::SyntaxClassifier(sense_idx),
                            &mut sense.syntax.classifier,
                            rc,
                        );

                        let mod_t = EditorTarget::SyntaxCanModify(sense_idx);
                        render_key_label(ui, "Can modify noun:", &SYNTAX_CAN_MODIFY, mod_t, rc);
                        wrap_value_slot(ui, rc.is_value_selected(mod_t), |ui| {
                            let mut can_mod = sense.syntax.can_modify.unwrap_or(false);
                            if ui.checkbox(&mut can_mod, "").changed() {
                                sense.syntax.can_modify = if can_mod { Some(true) } else { None };
                                changed = true;
                            }
                        });
                        ui.end_row();
                    });
            });

        changed
    }

    fn render_examples(
        ui: &mut egui::Ui,
        sense_idx: usize,
        examples: &mut Vec<Example>,
        rc: &mut EditorRenderCtx<'_>,
    ) -> bool {
        let mut changed = false;

        ui.horizontal(|ui| {
            label_with_tooltip(ui, "Examples:", &SENSE_EXAMPLES);
            if ui.small_button("+ Add Example").clicked() {
                examples.push(Example::new_blank());
                changed = true;
            }
        });

        let mut remove_idx: Option<usize> = None;

        for (ex_idx, ex) in examples.iter_mut().enumerate() {
            ui.push_id((sense_idx, ex_idx), |ui| {
                egui::Frame::new()
                    .fill(theme::BG_ELEVATED)
                    .corner_radius(egui::CornerRadius::same(4))
                    .inner_margin(8.0)
                    .stroke(egui::Stroke::new(1.0, theme::BORDER_SUBTLE))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(format!("Example #{}", ex_idx + 1));
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.small_button("x").clicked() {
                                        remove_idx = Some(ex_idx);
                                    }
                                },
                            );
                        });

                        egui::Grid::new(format!("ex_grid_{}_{}", sense_idx, ex_idx))
                            .num_columns(2)
                            .spacing([12.0, 4.0])
                            .show(ui, |ui| {
                                let con_t = EditorTarget::ExampleConlang(sense_idx, ex_idx);
                                render_key_label(ui, "Conlang:", &EXAMPLE_CONLANG, con_t, rc);
                                changed |= wrap_value_slot(ui, rc.is_value_selected(con_t), |ui| {
                                    let resp = ui.text_edit_singleline(&mut ex.conlang);
                                    let mut c =
                                        handle_text_edit_hook(ui, &resp, &mut ex.conlang, con_t, rc);
                                    c |= resp.changed();
                                    if c {
                                        ex.ipa = lemma_to_ipa_formatted(&ex.conlang);
                                    }
                                    c
                                });
                                ui.end_row();

                                let ipa_t = EditorTarget::ExampleIpa(sense_idx, ex_idx);
                                render_key_label(ui, "IPA:", &EXAMPLE_IPA, ipa_t, rc);
                                changed |= wrap_value_slot(ui, rc.is_value_selected(ipa_t), |ui| {
                                    let resp = ui.text_edit_singleline(&mut ex.ipa);
                                    handle_text_edit_hook(ui, &resp, &mut ex.ipa, ipa_t, rc)
                                        | resp.changed()
                                });
                                ui.end_row();

                                let gl_t = EditorTarget::ExampleGlossLine(sense_idx, ex_idx);
                                render_key_label(ui, "Gloss line:", &EXAMPLE_GLOSS_LINE, gl_t, rc);
                                changed |= wrap_value_slot(ui, rc.is_value_selected(gl_t), |ui| {
                                    let resp = ui.text_edit_singleline(&mut ex.gloss_line);
                                    handle_text_edit_hook(ui, &resp, &mut ex.gloss_line, gl_t, rc)
                                        | resp.changed()
                                });
                                ui.end_row();

                                let tr_t = EditorTarget::ExampleTranslation(sense_idx, ex_idx);
                                render_key_label(ui, "Translation:", &EXAMPLE_TRANSLATION, tr_t, rc);
                                changed |= wrap_value_slot(ui, rc.is_value_selected(tr_t), |ui| {
                                    let resp = ui.text_edit_singleline(&mut ex.translation);
                                    handle_text_edit_hook(ui, &resp, &mut ex.translation, tr_t, rc)
                                        | resp.changed()
                                });
                                ui.end_row();
                            });
                    });
            });
        }

        if let Some(idx) = remove_idx {
            examples.remove(idx);
            changed = true;
        }

        changed
    }

    fn render_etymology(
        ui: &mut egui::Ui,
        entry: &mut LexiconEntry,
        rc: &mut EditorRenderCtx<'_>,
    ) -> bool {
        let mut changed = false;

        let state = egui::collapsing_header::CollapsingState::load_with_default_open(
            ui.ctx(),
            Self::etym_header_id(),
            false,
        );
        state
            .show_header(ui, |ui| {
                ui.strong("Etymology");
            })
            .body(|ui| {
                egui::Grid::new("etym_grid")
                    .num_columns(2)
                    .spacing([12.0, 6.0])
                    .show(ui, |ui| {
                        render_key_label(
                            ui,
                            "Origin:",
                            &ETYMOLOGY_ORIGIN,
                            EditorTarget::EtymOrigin,
                            rc,
                        );
                        wrap_value_slot(ui, rc.is_value_selected(EditorTarget::EtymOrigin), |ui| {
                            egui::ComboBox::from_id_salt("etym_origin_combo")
                                .selected_text(&entry.etymology.origin)
                                .show_ui(ui, |ui| {
                                    for &origin in ORIGIN_OPTIONS {
                                        if ui
                                            .selectable_value(
                                                &mut entry.etymology.origin,
                                                origin.to_string(),
                                                origin,
                                            )
                                            .changed()
                                        {
                                            changed = true;
                                        }
                                    }
                                });
                        });
                        ui.end_row();

                        render_key_label(
                            ui,
                            "Derived from (comma IDs):",
                            &ETYMOLOGY_DERIVED_FROM,
                            EditorTarget::EtymDerivedFrom,
                            rc,
                        );
                        changed |= wrap_value_slot(ui, rc.is_value_selected(EditorTarget::EtymDerivedFrom), |ui| {
                            Self::comma_list_edit(
                                ui,
                                "etym_derived_from",
                                &mut entry.etymology.derived_from,
                                EditorTarget::EtymDerivedFrom,
                                rc,
                            )
                        });
                        ui.end_row();

                        render_key_label(
                            ui,
                            "Notes:",
                            &ETYMOLOGY_NOTES,
                            EditorTarget::EtymNotes,
                            rc,
                        );
                        changed |= wrap_value_slot(ui, rc.is_value_selected(EditorTarget::EtymNotes), |ui| {
                            let resp = ui.text_edit_multiline(&mut entry.etymology.notes);
                            handle_text_edit_hook(
                                ui,
                                &resp,
                                &mut entry.etymology.notes,
                                EditorTarget::EtymNotes,
                                rc,
                            ) | resp.changed()
                        });
                        ui.end_row();
                    });
            });

        changed
    }

    fn opt_text_row(
        ui: &mut egui::Ui,
        label: &str,
        doc: &FieldDoc,
        target: EditorTarget,
        value: &mut Option<String>,
        rc: &mut EditorRenderCtx<'_>,
    ) -> bool {
        render_key_label(ui, label, doc, target, rc);
        let changed = wrap_value_slot(ui, rc.is_value_selected(target), |ui| {
            let mut buf = value.clone().unwrap_or_default();
            let resp = ui.text_edit_singleline(&mut buf);
            let mut c = handle_text_edit_hook(ui, &resp, &mut buf, target, rc);
            c |= resp.changed();
            if c {
                *value = if buf.trim().is_empty() {
                    None
                } else {
                    Some(buf)
                };
            }
            c
        });
        ui.end_row();
        changed
    }

    /// Comma-separated list editor that preserves trailing commas/whitespace while focused.
    fn comma_list_edit(
        ui: &mut egui::Ui,
        field_key: &str,
        items: &mut Vec<String>,
        target: EditorTarget,
        rc: &mut EditorRenderCtx<'_>,
    ) -> bool {
        let buf_id = ui.make_persistent_id(("comma_list_buf", &rc.entry_id, field_key));
        let is_focused_id = ui.make_persistent_id(("comma_list_focused", &rc.entry_id, field_key));

        let was_focused = ui
            .ctx()
            .data(|d| d.get_temp::<bool>(is_focused_id))
            .unwrap_or(false);

        let mut buf = if was_focused {
            ui.ctx()
                .data(|d| d.get_temp::<String>(buf_id))
                .unwrap_or_else(|| items.join(", "))
        } else {
            items.join(", ")
        };

        let resp = ui.text_edit_singleline(&mut buf);
        let mut changed = handle_text_edit_hook(ui, &resp, &mut buf, target, rc);
        changed |= resp.changed();

        if changed {
            *items = buf
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
        }

        let now_focused = resp.has_focus();
        ui.ctx().data_mut(|d| {
            d.insert_temp(is_focused_id, now_focused);
            if now_focused {
                d.insert_temp(buf_id, buf);
            } else {
                d.remove::<String>(buf_id);
            }
        });

        changed
    }
}

struct EditorRenderCtx<'a> {
    entry_id: String,
    targets: &'a [EditorTarget],
    active_target: Option<EditorTarget>,
    do_scroll: bool,
    vim: &'a mut VimNavState,
}

impl EditorRenderCtx<'_> {
    fn is_value_selected(&self, target: EditorTarget) -> bool {
        self.active_target == Some(target) && self.vim.editor_on_value
    }
}

fn render_key_label(
    ui: &mut egui::Ui,
    label: &str,
    doc: &FieldDoc,
    target: EditorTarget,
    rc: &mut EditorRenderCtx<'_>,
) {
    let selected_key = rc.active_target == Some(target) && !rc.vim.editor_on_value;
    let resp = ui
        .horizontal(|ui| {
            if selected_key {
                ui.label(egui::RichText::new("▸").color(theme::ACCENT_WHITE).strong());
            }
            label_with_tooltip(ui, label, doc)
        })
        .inner;

    if rc.active_target == Some(target) && rc.do_scroll {
        resp.scroll_to_me(Some(egui::Align::Center));
    }
}

fn wrap_value_slot<R>(
    ui: &mut egui::Ui,
    selected_val: bool,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let frame = if selected_val {
        egui::Frame::NONE
            .stroke(egui::Stroke::new(1.5, theme::ACCENT_WHITE))
            .corner_radius(egui::CornerRadius::same(4))
            .inner_margin(egui::Margin::same(2))
    } else {
        egui::Frame::NONE
    };
    frame.show(ui, add).inner
}

fn handle_text_edit_hook(
    ui: &egui::Ui,
    resp: &egui::Response,
    text: &mut String,
    target: EditorTarget,
    rc: &mut EditorRenderCtx<'_>,
) -> bool {
    if rc.vim.request_focus_target == Some(target) {
        resp.request_focus();
        rc.vim.request_focus_target = None;
    }
    if resp.gained_focus() {
        rc.vim.area = ActiveArea::Editor;
        rc.vim.mode = VimMode::Insert;
        rc.vim.editor_on_value = true;
        if let Some(idx) = rc.targets.iter().position(|&t| t == target) {
            rc.vim.editor_cursor = idx;
        }
    }
    handle_text_edit_vim(ui, resp, text, rc.vim)
}
