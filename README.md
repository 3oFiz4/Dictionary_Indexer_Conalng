# Conlang Dictionary Indexer

A fast, keyboard-driven desktop lexicon editor and live composer built in **Rust** (`eframe` / `egui`) for isolating ("Lego-block") constructed languages — tailored for **Rive** and **RavenScript**.

---

## Features

- **Lexicon Editor & Schema**: Structured JSON dictionary (`example.json`) supporting permanent IDs (`lex_XXXX`), keybind lemmas, native script, IPA, compound component links, multi-sense entries, syntax frames, etymology, and tags. See [`explanation.md`](./explanation.md) for the full schema.
- **Live RavenScript Previewer**: Renders native SVG glyphs and pitch-accent anchors directly from IPA using the Glpyher layout engine (`assets/raven.glpyher`).
- **Phonemes & Audio Reference Panel**: Interactive consonant/vowel/pitch-accent inventory with Type-keybind insertion and real WAV phoneme & example word audio playback (`phonetic_sounds/`).
- **Live English-to-Conlang Translator**: Type English words with **live autocomplete** (`↑`/`↓`, `Tab`, or click), automatic **SOV word-order reordering**, **post-noun/post-verb particle attachment**, **live RavenScript preview**, copyable Script/IPA/Keybind/Gloss outputs, and clickable token breakdown chips.
- **Gloss & IPA Collision Detector**: Automatically flags entries that collide in normalized IPA or gloss across the sidebar (`⚠` badge + *Collisions only* filter), top-bar inspector window, and in-editor warning banner with one-click navigation.
- **Vim-Style Navigation**: Modal Normal/Insert keybindings for rapid browsing, searching, editing, and undoing (`:h` inside the app for full keybind help).
- **LLM Compact Prompt Export**: Generates a token-efficient lexicon summary ready to paste into LLM prompts.
- **Scales Smoothly**: Virtualized lexicon list (`show_rows`), O(1) per-entry undo stack, and revision-cached collision/search/translator indices keep the UI snappy with hundreds or thousands of entries.

---

## Language Documentation

- [`GRAMMAR.md`](./GRAMMAR.md) — Core Rive grammar reference: SOV word order, Body–Head / Head–Body (`h`) noun phrases, pronouns & plurality (`rɪ`), demonstratives, interrogatives, `CV(V)` phonotactics, Noun→Verb (`+ ʊ`) verbalization, and Japanese-inspired particles & Lego-block compounds.
- [`explanation.md`](./explanation.md) — Detailed field-by-field documentation of the `example.json` schema.

---

## Project Structure

```text
├── src/
│   ├── main.rs                # Entrypoint & window setup
│   ├── app.rs                 # Main application state, Vim navigation, undo & collision UI
│   ├── models.rs              # Dictionary/Lexicon schema & collision detector
│   ├── phonology.rs           # Type-keybind <-> IPA <-> RavenScript rules & phoneme inventory
│   ├── storage.rs             # JSON load/save repository
│   ├── audio.rs               # Rodio WAV audio player
│   └── ui/
│       ├── list_panel.rs      # Virtualized lexicon sidebar with search, POS & collision filters
│       ├── editor_panel.rs    # Multi-sense entry editor
│       ├── translator_panel.rs# Live English-to-Conlang composer with SOV & autocomplete
│       ├── phonemes_panel.rs  # Interactive phoneme chart & audio preview
│       ├── script_preview.rs  # SVG RavenScript live renderer
│       ├── keybinds.rs        # Vim modal keybind engine & help window
│       ├── theme.rs           # High-contrast dark theme
│       └── tooltips.rs        # Field documentation tooltips
├── assets/                    # RavenScript font, glyphs & Glpyher project
├── phonetic_sounds/           # Phoneme & example word WAV audio clips
├── example.json               # Rive lexicon (799 core entries)
├── GRAMMAR.md                 # Rive grammar & coinage constraints
└── explanation.md             # Lexicon JSON schema guide
```

---

## Building & Running

Requires Rust (2021 edition) and the companion local `glpyher` crate referenced in `Cargo.toml`.

```bash
# Run tests
cargo test

# Launch the application
cargo run --release
```
