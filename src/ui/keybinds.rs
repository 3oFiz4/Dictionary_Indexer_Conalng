use crate::ui::theme;
use eframe::egui;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ActiveArea {
    #[default]
    Lexicon,
    Editor,
    Phonemes,
    PosFilter,
}

impl ActiveArea {
    pub fn label(self) -> &'static str {
        match self {
            ActiveArea::Lexicon => "LEXICON",
            ActiveArea::Editor => "EDITOR",
            ActiveArea::Phonemes => "PHONEMES",
            ActiveArea::PosFilter => "POS FILTER",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VimMode {
    #[default]
    Normal,
    Insert,
}

impl VimMode {
    pub fn label(self) -> &'static str {
        match self {
            VimMode::Normal => "NORMAL",
            VimMode::Insert => "INSERT",
        }
    }
}

/// Identifies a navigable key/row inside `EntryEditorPanel`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorTarget {
    CoreId,
    CoreLemma,
    CoreScript,
    CoreIpa,
    CoreComponents,
    CoreTags,
    SensePos(usize),
    SenseGloss(usize),
    SenseDefinition(usize),
    SenseDomain(usize),
    SenseRegister(usize),
    SyntaxFrame(usize),
    SyntaxTransitivity(usize),
    SyntaxSlot(usize),
    SyntaxPattern(usize),
    SyntaxClassifier(usize),
    SyntaxCanModify(usize),
    ExampleConlang(usize, usize),
    ExampleIpa(usize, usize),
    ExampleGlossLine(usize, usize),
    ExampleTranslation(usize, usize),
    EtymOrigin,
    EtymDerivedFrom,
    EtymNotes,
}

impl EditorTarget {
    /// Returns the owning sense index if this target lies inside a sense or example.
    pub fn sense_index(self) -> Option<usize> {
        match self {
            EditorTarget::SensePos(s)
            | EditorTarget::SenseGloss(s)
            | EditorTarget::SenseDefinition(s)
            | EditorTarget::SenseDomain(s)
            | EditorTarget::SenseRegister(s)
            | EditorTarget::SyntaxFrame(s)
            | EditorTarget::SyntaxTransitivity(s)
            | EditorTarget::SyntaxSlot(s)
            | EditorTarget::SyntaxPattern(s)
            | EditorTarget::SyntaxClassifier(s)
            | EditorTarget::SyntaxCanModify(s)
            | EditorTarget::ExampleConlang(s, _)
            | EditorTarget::ExampleIpa(s, _)
            | EditorTarget::ExampleGlossLine(s, _)
            | EditorTarget::ExampleTranslation(s, _) => Some(s),
            _ => None,
        }
    }

    pub fn is_text_editable(self) -> bool {
        !matches!(
            self,
            EditorTarget::CoreId
                | EditorTarget::SensePos(_)
                | EditorTarget::SyntaxCanModify(_)
                | EditorTarget::EtymOrigin
        )
    }
}

/// Central Neovim-like navigation & modal state shared across panels.
pub struct VimNavState {
    pub area: ActiveArea,
    pub mode: VimMode,
    pub pending: String,
    pub pending_time: f64,
    pub last_j_time: Option<f64>,
    pub show_help: bool,

    // Editor key/value focus state
    pub editor_cursor: usize,
    pub editor_on_value: bool,
    pub request_focus_target: Option<EditorTarget>,
    pub request_focus_search: bool,
    pub request_focus_language: bool,

    // Phonemes navigation state
    pub phoneme_cursor: usize,
    pub phoneme_example_open: bool,
    pub phoneme_example_cursor: usize,
}

impl Default for VimNavState {
    fn default() -> Self {
        Self {
            area: ActiveArea::Lexicon,
            mode: VimMode::Normal,
            pending: String::new(),
            pending_time: 0.0,
            last_j_time: None,
            show_help: false,
            editor_cursor: 0,
            editor_on_value: false,
            request_focus_target: None,
            request_focus_search: false,
            request_focus_language: false,
            phoneme_cursor: 0,
            phoneme_example_open: false,
            phoneme_example_cursor: 0,
        }
    }
}

/// Handles `jk` chord to leave Insert mode inside any `TextEdit`, returning `true` if `text` was modified.
pub fn handle_text_edit_vim(
    ui: &egui::Ui,
    resp: &egui::Response,
    text: &mut String,
    vim: &mut VimNavState,
) -> bool {
    if !resp.has_focus() {
        return false;
    }
    let now = ui.input(|i| i.time);
    let mut typed_j = false;
    let mut typed_k = false;
    let mut other_input = false;
    ui.input(|i| {
        for ev in &i.events {
            match ev {
                egui::Event::Text(s) if s == "j" => typed_j = true,
                egui::Event::Text(s) if s == "k" => typed_k = true,
                egui::Event::Text(_) => other_input = true,
                egui::Event::Key {
                    key:
                        egui::Key::Backspace
                        | egui::Key::Delete
                        | egui::Key::ArrowLeft
                        | egui::Key::ArrowRight,
                    pressed: true,
                    ..
                } => other_input = true,
                _ => {}
            }
        }
    });

    if typed_k && vim.last_j_time.is_some_and(|t| now - t <= 0.35) {
        vim.last_j_time = None;
        vim.mode = VimMode::Normal;
        resp.surrender_focus();
        if let Some(pos) = text.rfind("jk") {
            text.replace_range(pos..pos + 2, "");
            return true;
        }
        return false;
    }

    if typed_j {
        vim.last_j_time = Some(now);
    } else if other_input {
        vim.last_j_time = None;
    }
    false
}

/// Renders the `:h` keybind helper modal in the Vercel `#000` / `#fff` theme.
pub fn render_keybind_help_window(ctx: &egui::Context, open: &mut bool) {
    if !*open {
        return;
    }

    let mut is_open = *open;
    egui::Window::new("Keybinds & Shortcuts (:h)")
        .open(&mut is_open)
        .default_width(540.0)
        .resizable(true)
        .show(ctx, |ui| {
            egui::ScrollArea::vertical().max_height(460.0).show(ui, |ui| {
                help_section(
                    ui,
                    "Global",
                    &[
                        ("<C-s> / <C-S>", "Save / Save As"),
                        ("<C-o>", "Open dictionary JSON"),
                        ("<C-r>", "Rename language (top bar)"),
                        ("gl", "Focus Lexicon panel"),
                        ("gf", "Focus Editor (Focus) panel"),
                        ("gp", "Toggle Phonemes helper panel"),
                        ("gP", "Focus POS filter (h/j move, l enter, h leave)"),
                        ("u", "Undo last change"),
                        ("zC / zE", "Toggle Core Identity / Etymology"),
                        (":h", "Toggle this keybind helper"),
                    ],
                );
                ui.add_space(8.0);
                help_section(
                    ui,
                    "Lexicon Area",
                    &[
                        ("j / k", "Move entry selection down / up"),
                        ("gg / G", "Jump to top / bottom entry"),
                        ("l / o", "Open selected entry in Focus (Editor) area"),
                        ("a", "Add new entry"),
                        ("d", "Delete selected entry"),
                        ("/", "Focus Search input (Esc to leave)"),
                    ],
                );
                ui.add_space(8.0);
                help_section(
                    ui,
                    "Focus (Editor) Area",
                    &[
                        ("j / k", "Move between field keys"),
                        ("l / h", "Enter value position / Leave value position"),
                        ("i", "Enter Insert mode on value (or toggle combo/check)"),
                        ("Esc / jk", "Leave Insert mode back to Normal"),
                        ("as / ae", "Add new Sense / Add Example on current Sense"),
                        ("z1..z9", "Expand / Collapse Sense #N"),
                        ("d", "Remove current Sense"),
                    ],
                );
                ui.add_space(8.0);
                help_section(
                    ui,
                    "Phonemes Area",
                    &[
                        ("j / k", "Select vowel, consonant, or pitch accent"),
                        ("gg / G", "Jump to top / bottom phoneme"),
                        ("p", "Play selected phoneme sound"),
                        ("i", "Insert selected keybind into Lemma"),
                        ("e", "Open Example popup (j/k move, l play, h leave)"),
                    ],
                );
            });
        });
    *open = is_open;
}

fn help_section(ui: &mut egui::Ui, title: &str, rows: &[(&str, &str)]) {
    ui.label(egui::RichText::new(title).color(theme::ACCENT_WHITE).strong());
    ui.add_space(2.0);
    egui::Grid::new(format!("help_{title}"))
        .num_columns(2)
        .striped(true)
        .spacing([16.0, 4.0])
        .show(ui, |ui| {
            for &(keys, desc) in rows {
                ui.label(
                    egui::RichText::new(keys)
                        .monospace()
                        .color(theme::ACCENT_WHITE)
                        .strong(),
                );
                ui.label(egui::RichText::new(desc).color(theme::TEXT_PRIMARY));
                ui.end_row();
            }
        });
}
