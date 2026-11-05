# Rive Lexicon Schema Explanation

This document explains every key in [`example.json`](./example.json), designed for an isolating ("Lego-block") conlang and optimized for both human traceability and LLM phrase generation.

---

## Top-Level Keys

| Key | Purpose |
| :--- | :--- |
| `meta` | File-level metadata so tools and LLMs know what language and schema version they are reading. |
| `lexicon` | Array of all vocabulary entries. |

---

## `meta` Keys

| Key | Purpose |
| :--- | :--- |
| `language` | Name of the conlang (`"Rive"`). Useful if you ever manage multiple languages or dialects. |
| `schema_version` | Semantic version (`"1.0.0"`) of the JSON structure. Lets you safely write migration scripts if you add or rename keys at 1,000+ entries. |
| `updated_at` | ISO date (`YYYY-MM-DD`) of the last edit for tracking changes. |

---

## `lexicon[]` Entry Keys

| Key | Purpose |
| :--- | :--- |
| `id` | **Permanent unique identifier** (e.g., `"lex_0001"`). Never changes even if you tweak spelling; used by `components`, `classifier`, and `derived_from` so links never break. |
| `lemma` | The canonical romanized/written form of the word (`"kora"`). |
| `script` | Native orthography / conscript representation (`"𐌊𐌏𐌓𐌀"`). |
| `ipa` | Pronunciation in International Phonetic Alphabet (`"/ˈko.ɾa/"`). |
| `components` | Array of `id`s that make up this word if it is a **Lego-block compound** (empty `[]` for atomic base words; e.g., `["lex_0001", "lex_0009"]` for a compound). |
| `senses` | Array of meanings/functions for this word. Keeping senses as an array handles polysemy (one block, multiple uses). |
| `etymology` | Historical/creation origin of the word. |
| `tags` | Freeform labels (`"swadesh-100"`, `"core"`, `"grammar"`) for filtering, subsets, or building compact LLM prompts. |

---

## `senses[]` Keys

| Key | Purpose |
| :--- | :--- |
| `pos` | Part of speech / functional role **for this specific sense** (`"noun"`, `"verb"`, `"particle"`, `"classifier"`, `"modifier"`). Placed per-sense because isolating words often shift roles by position. |
| `gloss` | Short 1–3 word label (`"water"`, `"PFV (completed action)"`) used for quick lookup and compact LLM prompts. |
| `definition` | Full human/LLM-readable explanation of meaning, nuances, and boundaries. |
| `syntax` | **Combinatorial rules** telling an LLM how to snap this block into a phrase:<br>• **Nouns:** `can_modify` (can it precede/modify another noun?), `classifier` (ID of its measure word).<br>• **Particles:** `slot` (e.g., `"post-verb"`), `pattern` (e.g., `"V + ta"`).<br>• **Verbs:** `frame` (e.g., `"SUBJ V OBJ"`), `transitivity`. |
| `domain` | Semantic category (`"nature"`, `"grammar"`, `"action"`) for topic-based indexing or RAG retrieval. |
| `register` | Formality/tone (`"neutral"`, `"formal"`, `"slang"`, `"archaic"`). |
| `examples` | Array of real usage examples for this sense. |

---

## `examples[]` Keys

| Key | Purpose |
| :--- | :--- |
| `conlang` | Example phrase/sentence in Rive (`"Mi nua ta kora."`). |
| `ipa` | Full-sentence pronunciation (captures any sandhi, tone, or stress shifts if applicable). |
| `gloss_line` | Interlinear word-by-word gloss (`"1SG drink PFV water"`). **Critical for LLMs**—it maps each Lego block directly to its role in order. |
| `translation` | Natural English translation (`"I drank the water."`). |

---

## `etymology` Keys

| Key | Purpose |
| :--- | :--- |
| `origin` | How the word entered the language (`"a_priori"`, `"a_posteriori"`, `"loan"`, `"compound"`). |
| `derived_from` | Array of `id`s this word evolved from (empty `[]` for primary roots). Keeps word lineage traceable. |
| `notes` | Freeform design notes (e.g., why you coined it, sound changes, semantic drift). |
