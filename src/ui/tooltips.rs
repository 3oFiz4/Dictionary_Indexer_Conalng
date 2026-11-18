use crate::ui::theme;
use eframe::egui;

/// Documentation metadata shown in a hover tooltip above the cursor for a field label.
pub struct FieldDoc {
    pub title: &'static str,
    pub purpose: &'static str,
    pub example: &'static str,
    pub constraint: &'static str,
}

/// Renders a label that shows a tooltip right above the cursor when hovered.
pub fn label_with_tooltip(ui: &mut egui::Ui, label: &str, doc: &FieldDoc) -> egui::Response {
    let resp = ui.add(egui::Label::new(label).sense(egui::Sense::hover()));
    if resp.hovered() {
        if let Some(pointer_pos) = ui.ctx().pointer_hover_pos() {
            let tooltip_id = resp.id.with("key_tooltip");
            let expected_size = egui::AreaState::load(ui.ctx(), tooltip_id)
                .and_then(|s| s.size)
                .unwrap_or_else(|| {
                    ui.ctx().request_repaint();
                    egui::vec2(330.0, 88.0)
                });
            let screen_rect = ui.ctx().screen_rect();
            let gap = 10.0;
            let fits_above =
                pointer_pos.y - gap - expected_size.y >= screen_rect.top() + 4.0;

            let (pivot, pos) = if fits_above {
                let half_w = expected_size.x * 0.5;
                let min_x = screen_rect.left() + half_w + 8.0;
                let max_x = (screen_rect.right() - half_w - 8.0).max(min_x);
                (
                    egui::Align2::CENTER_BOTTOM,
                    egui::pos2(pointer_pos.x.clamp(min_x, max_x), pointer_pos.y - gap),
                )
            } else {
                // Near the top edge (e.g. `ID:`): place to the right of the label so it never covers the cursor.
                let pos_x = (resp.rect.right() + 10.0)
                    .min((screen_rect.right() - expected_size.x - 8.0).max(8.0));
                let pos_y = (pointer_pos.y - expected_size.y * 0.5)
                    .clamp(screen_rect.top() + 6.0, (screen_rect.bottom() - expected_size.y - 6.0).max(6.0));
                (egui::Align2::LEFT_TOP, egui::pos2(pos_x, pos_y))
            };

            egui::Area::new(tooltip_id)
                .kind(egui::UiKind::Popup)
                .order(egui::Order::Tooltip)
                .interactable(false)
                .default_width(340.0)
                .pivot(pivot)
                .fixed_pos(pos)
                .constrain(true)
                .show(ui.ctx(), |ui| {
                    egui::Frame::popup(ui.style())
                        .fill(theme::BG_SURFACE)
                        .stroke(egui::Stroke::new(1.0, theme::BORDER_STRONG))
                        .inner_margin(egui::Margin::same(8))
                        .show(ui, |ui| {
                            ui.set_max_width(340.0);
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.label(egui::RichText::new(doc.title).color(theme::ACCENT_WHITE).strong());
                            ui.label(egui::RichText::new(doc.purpose).color(theme::TEXT_PRIMARY));
                            ui.add_space(2.0);
                            ui.label(
                                egui::RichText::new(format!("Example: {}", doc.example))
                                    .color(theme::TEXT_MUTED)
                                    .italics(),
                            );
                            ui.label(
                                egui::RichText::new(format!("Constraint: {}", doc.constraint))
                                    .color(theme::TEXT_MUTED),
                            );
                        });
                });
        }
    }
    resp
}

pub const META_LANGUAGE: FieldDoc = FieldDoc {
    title: "Language (meta.language)",
    purpose: "Name of the conlang or dialect this dictionary documents.",
    example: "\"Rive\"",
    constraint: "Non-empty string; identifies the language for tools and LLM prompts.",
};

pub const LIST_SEARCH: FieldDoc = FieldDoc {
    title: "Search Filter",
    purpose: "Filters entries by matching ID, lemma, script, tags, gloss, or definition.",
    example: "\"water\" or \"lex_0001\"",
    constraint: "Case-insensitive substring match; leave empty to show all entries.",
};

pub const LIST_POS_FILTER: FieldDoc = FieldDoc {
    title: "POS Filter",
    purpose: "Restricts the lexicon list to entries containing at least one sense with this part of speech.",
    example: "\"noun\" or \"particle\"",
    constraint: "Must be \"all\" or one of the supported POS categories.",
};

pub const ENTRY_ID: FieldDoc = FieldDoc {
    title: "ID (id)",
    purpose: "Permanent unique identifier used by components, classifiers, and etymology links so references never break.",
    example: "\"lex_0001\"",
    constraint: "Read-only; unique across the lexicon (auto-generated as lex_XXXX).",
};

pub const ENTRY_LEMMA: FieldDoc = FieldDoc {
    title: "Lemma (lemma)",
    purpose: "Canonical romanized or written citation form of the word.",
    example: "\"kora\"",
    constraint: "Required non-empty string; should represent the base dictionary headword.",
};

pub const ENTRY_SCRIPT: FieldDoc = FieldDoc {
    title: "Script (script)",
    purpose: "Native orthography or conscript representation of the word.",
    example: "\"𐌊𐌏𐌓𐌀\"",
    constraint: "Optional Unicode string; leave empty if the language has no separate script.",
};

pub const ENTRY_IPA: FieldDoc = FieldDoc {
    title: "IPA (ipa)",
    purpose: "Standard citation pronunciation in the International Phonetic Alphabet.",
    example: "\"/ˈko.ɾa/\"",
    constraint: "Optional string; conventionally enclosed in slashes /.../ or brackets [...].",
};

pub const ENTRY_COMPONENTS: FieldDoc = FieldDoc {
    title: "Components (components)",
    purpose: "Ordered list of entry IDs that combine to form this Lego-block compound word.",
    example: "lex_0001, lex_0009",
    constraint: "Comma-separated valid entry IDs; leave empty for atomic base roots.",
};

pub const ENTRY_TAGS: FieldDoc = FieldDoc {
    title: "Tags (tags)",
    purpose: "Freeform labels for filtering, grouping subsets, or building compact LLM prompts.",
    example: "swadesh-100, core, grammar",
    constraint: "Comma-separated strings; whitespace around commas is trimmed.",
};

pub const SENSE_POS: FieldDoc = FieldDoc {
    title: "Part of Speech (senses[].pos)",
    purpose: "Grammatical or functional role for this specific sense (isolating words can shift roles by position).",
    example: "\"noun\", \"verb\", \"particle\", \"classifier\"",
    constraint: "Must be selected from the predefined POS options.",
};

pub const SENSE_GLOSS: FieldDoc = FieldDoc {
    title: "Gloss (senses[].gloss)",
    purpose: "Short 1-3 word label used for quick lookup, sidebar display, and compact LLM prompts.",
    example: "\"water\" or \"PFV (completed action)\"",
    constraint: "Keep concise (1-3 words); used as the primary summary label.",
};

pub const SENSE_DEFINITION: FieldDoc = FieldDoc {
    title: "Definition (senses[].definition)",
    purpose: "Full human- and LLM-readable explanation of meaning, nuances, and usage boundaries.",
    example: "\"Fresh, flowing water suitable for drinking.\"",
    constraint: "Optional multiline text; write clear prose distinguishing this sense from others.",
};

pub const SENSE_DOMAIN: FieldDoc = FieldDoc {
    title: "Domain (senses[].domain)",
    purpose: "Semantic category for topic-based indexing or retrieval.",
    example: "\"nature\", \"grammar\", \"action\"",
    constraint: "Single lowercase keyword recommended (defaults to \"general\").",
};

pub const SENSE_REGISTER: FieldDoc = FieldDoc {
    title: "Register (senses[].register)",
    purpose: "Formality level or stylistic tone of this sense.",
    example: "\"neutral\", \"formal\", \"slang\", \"archaic\"",
    constraint: "Short lowercase descriptor (defaults to \"neutral\").",
};

pub const SYNTAX_FRAME: FieldDoc = FieldDoc {
    title: "Frame (syntax.frame)",
    purpose: "Clause-level argument template showing how a verb or predicate combines with arguments.",
    example: "\"SUBJ V OBJ\"",
    constraint: "Optional; omitted from JSON when empty. Typically used on verbs.",
};

pub const SYNTAX_TRANSITIVITY: FieldDoc = FieldDoc {
    title: "Transitivity (syntax.transitivity)",
    purpose: "Valency or object-taking behavior of a verb sense.",
    example: "\"transitive\", \"intransitive\", \"ditransitive\"",
    constraint: "Optional; omitted from JSON when empty. Typically used on verbs.",
};

pub const SYNTAX_SLOT: FieldDoc = FieldDoc {
    title: "Slot (syntax.slot)",
    purpose: "Positional attachment site where a particle or modifier snaps into a phrase.",
    example: "\"post-verb\", \"clause-initial\"",
    constraint: "Optional; omitted from JSON when empty. Typically used on particles.",
};

pub const SYNTAX_PATTERN: FieldDoc = FieldDoc {
    title: "Pattern (syntax.pattern)",
    purpose: "Concrete combinatorial construction showing how this block appears in context.",
    example: "\"V + ta\"",
    constraint: "Optional; omitted from JSON when empty. Typically used on particles/modifiers.",
};

pub const SYNTAX_CLASSIFIER: FieldDoc = FieldDoc {
    title: "Classifier ID (syntax.classifier)",
    purpose: "ID of the measure word / classifier entry required when counting or quantifying this noun.",
    example: "\"lex_0042\"",
    constraint: "Optional valid entry ID (e.g. lex_XXXX); omitted from JSON when empty.",
};

pub const SYNTAX_CAN_MODIFY: FieldDoc = FieldDoc {
    title: "Can Modify Noun (syntax.can_modify)",
    purpose: "Indicates whether this word can precede or directly modify another noun in a phrase.",
    example: "Checked (true)",
    constraint: "Optional boolean; omitted from JSON when unchecked.",
};

pub const SENSE_EXAMPLES: FieldDoc = FieldDoc {
    title: "Examples (senses[].examples)",
    purpose: "Real usage sentences illustrating this specific sense in context.",
    example: "1+ example blocks per sense",
    constraint: "Array of example objects; each example has conlang, ipa, gloss_line, and translation.",
};

pub const EXAMPLE_CONLANG: FieldDoc = FieldDoc {
    title: "Conlang (examples[].conlang)",
    purpose: "Example phrase or sentence written in the target conlang.",
    example: "\"Mi nua ta kora.\"",
    constraint: "Should demonstrate the current sense in natural usage.",
};

pub const EXAMPLE_IPA: FieldDoc = FieldDoc {
    title: "Example IPA (examples[].ipa)",
    purpose: "Full-sentence pronunciation capturing sandhi, tone, or stress shifts.",
    example: "\"/mi ˈnu.a ta ˈko.ɾa/\"",
    constraint: "Optional IPA string for the full example sentence.",
};

pub const EXAMPLE_GLOSS_LINE: FieldDoc = FieldDoc {
    title: "Gloss Line (examples[].gloss_line)",
    purpose: "Interlinear word-by-word gloss mapping each Lego block directly to its role in order.",
    example: "\"1SG drink PFV water\"",
    constraint: "Align tokens 1-to-1 with words in the conlang sentence (critical for LLMs).",
};

pub const EXAMPLE_TRANSLATION: FieldDoc = FieldDoc {
    title: "Translation (examples[].translation)",
    purpose: "Natural English (or metalanguage) translation of the example sentence.",
    example: "\"I drank the water.\"",
    constraint: "Free idiomatic translation matching the conlang sentence.",
};

pub const ETYMOLOGY_ORIGIN: FieldDoc = FieldDoc {
    title: "Origin (etymology.origin)",
    purpose: "How the word entered the language.",
    example: "\"a_priori\", \"a_posteriori\", \"compound\", \"loan\"",
    constraint: "Must be selected from the predefined origin options.",
};

pub const ETYMOLOGY_DERIVED_FROM: FieldDoc = FieldDoc {
    title: "Derived From (etymology.derived_from)",
    purpose: "Ordered list of entry IDs from which this word historically evolved or was derived.",
    example: "lex_0001, lex_0005",
    constraint: "Comma-separated valid entry IDs; leave empty for primary roots.",
};

pub const ETYMOLOGY_NOTES: FieldDoc = FieldDoc {
    title: "Notes (etymology.notes)",
    purpose: "Freeform design notes explaining coinage rationale, sound changes, or semantic drift.",
    example: "\"Primary root.\"",
    constraint: "Optional multiline text.",
};
