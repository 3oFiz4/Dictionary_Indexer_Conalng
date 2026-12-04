# Rive Grammar Reference

This document summarizes the core grammatical rules of **Rive** alongside the lexicon in [`example.json`](./example.json).

---

## 1. Word Order

Rive follows **SOV (Subject–Object–Verb)** word order.

- When a sentence follows canonical SOV order, the Agentive/Topicative marker (`ra`) and Patientive/Accusative marker (`ʃ`) are frequently **omitted** and inferred from position.
- Explicit case particles are used for emphasis, disambiguation, or non-canonical ordering.

---

## 2. Noun Phrases: Body–Head vs. Head–Body (`h`)

Rive primarily uses a **Body–Head** modifier order:

- **Body–Head (default):** The possessed/modified element (**Body**) comes first, followed by the possessor/head (**Head**).
  - *Example:* `"Cake-Jordan"` → *Jordan's cake* (Cake = Body, Jordan = Head).
- **Head–Body (`h` construction):** Equivalent to English *"of"* (similar to Japanese *no*). Placing **`h`** directly after the first noun reverses or explicitly links the relation:
  - *Example:* `"CakehJordan"` → *cake of Jordan*.
  - With pronouns and interrogatives, attaching `h` forms possessives:
    - `ʋʌ\h` — *mine*
    - `vʌ\h` — *yours*
    - `hʌ\h` — *his / hers*
    - `vʌ/h` — *whose?*

---

## 3. Personal Pronouns & Plurality

Personal pronouns are invariant across **Subjective, Objective, Adjectival, and Reflexive** roles:

| Form | Keybind | IPA | Gloss | Possessive (`+h`) |
| :--- | :--- | :--- | :--- | :--- |
| `ʋʌ\` | `wv|_a\` | `/ʋʌ\`/ | I / me / my / myself | `ʋʌ\h` (mine) |
| `vʌ\` | `v|_a\` | `/vʌ\`/ | you / your / yourself | `vʌ\h` (yours) |
| `hʌ\` | `h|_a\` | `/hʌ\`/ | he / she / him / her / himself / herself | `hʌ\h` (his / hers) |
| `[null]` | *(omitted)* | `∅` | it (inferred from context, e.g., `[null] [rains]` = *"It rains"*) | — |

### Plurality Particle (`rɪ`)

- Attaches **right after a noun or pronoun** (`[noun]rɪ`).
- Combines with pronouns to form plural pronouns (*we, us, you all, they, them*) and with nouns/demonstratives to mark plurality.
  - `ʋʌ\rɪ` — *we / us*
  - `vʌ\rɪ` — *you (plural)*
  - `hʌ\rɪ` — *they / them*

---

## 4. Demonstratives

| Form | Keybind | IPA | Gloss | Notes |
| :--- | :--- | :--- | :--- | :--- |
| `zɪ` | `z=` | `/zɪ/` | this | Plurality-able (`zɪrɪ` = *these*) |
| `zɔ` | `z|o` | `/zɔ/` | that | Plurality-able (`zɔrɪ` = *those*) |

---

## 5. Interrogatives & Discourse Particles

| Form | Keybind | IPA | Gloss | Notes |
| :--- | :--- | :--- | :--- | :--- |
| `ʋʌ/` | `wv|_a/` | `/ʋʌ/`/ | what? | Rising pitch `/` |
| `vʌ/` | `v|_a/` | `/vʌ/`/ | who? | `vʌ/h` = *whose?* |
| `vɛ/` | `v|e/` | `/vɛ/`/ | which? | |
| `hɪ/` | `h=/` | `/hɪ/`/ | where? | |
| `he/` | `he/` | `/he/`/ | when? | |
| `jʌ/` | `y|_a/` | `/jʌ/`/ | why? | `j` is palatal approximant (like *y* in *you*) |
| `hʌ/` | `h|_a/` | `/hʌ/`/ | how? | |
| `+tɔ` | `t|o` | `/tɔ/` | also / too | Similar to Japanese *mo*; combines with case particles (e.g., `se` + `tɔ` → `setɔ`, like Japanese *demo*) |
| `+tʌ` | `t|_a` | `/tʌ/` | or / indefinite | Similar to Japanese *ka* |
| `+tʌ/` | `t|_a/` | `/tʌ/`/ | Q (interrogative) | Similar to Japanese sentence-final question particle *ka* |

### Truth Values

| Form | Keybind | IPA | Gloss | Notes |
| :--- | :--- | :--- | :--- | :--- |
| `ʌ\` | `|_a\` | `/ʌ\`/ | true / truth | Falling pitch `\` |
| `ʌ\:` | `|_a\:` | `/ʌ\:`/ | false / not true / wrong | `:` indicates shortened |

---

## 6. Grammatical Case Particles

Case particles attach directly to the end of their host word:

| Particle | Keybind | Slot | Function | Japanese Analogue |
| :--- | :--- | :--- | :--- | :--- |
| `ra` | `ra` | `[noun]ra` | Agentive / Topicative (often omitted in SOV; e.g., `ʋʌ\ra` = *"I"* as explicit subject) | *ga* (が) |
| `ʃ` | `sh` | `[noun]ʃ` | Patientive / Accusative (mostly inferred in SOV; e.g., `[hon]ʃ [agemasu]`) | *wo* (を) |
| `n` | `n` | `[noun/verb]n` | Dative / Directional / Beneficiary (all *ni* uses) | *ni* (に) |
| `se` | `se` | `[noun/verb]se` | Instrumental / Locative of action / Means (combines with `tɔ` → `setɔ` = *demo*) | *de* (で) |
| `ne` | `ne` | `[noun/verb]ne` | Comitative / Quotative / Conjunctive | *to* (と) |
| `h` | `h` | `[noun]h` | Genitive / Possessive / Head–Body linker (*"of"*) | *no* (の) |

---

## 7. Core Word Phonotactics & Coinage Constraints

> **Constraint for future coinage / LLMs:**
> - **Syllable shape:** Core/foundational **nouns and verbs** MUST strictly follow **`CV(V)`** — exactly **one onset consonant (`C`)** followed by **one or two vowels (`V` or `VV`)**. Do **not** coin vowel-initial content roots.
> - **Phoneme inventory:** Use only phonemes defined in [`src/phonology.rs`](./src/phonology.rs), with matching keybind (`lemma`), `script`, and `ipa`.
> - **Aesthetic inspiration:** Roots are coined as an *a priori* blend inspired by **Japanese** (open mora rhythm, crisp CV/CVV flow), **Latin** (sonorous stops, liquids, and clear vowel contrasts), and **Hebrew** (guttural/fricative color such as `h`, `x`, `ʃ`, `q`, `z`, `r` and compact foundational semantics).
> - **Uniqueness:** No word may collide in `script`, `ipa`, `lemma`, or `gloss` with existing particles, pronouns, or other lexicon entries.
> - **Syntax:** Verbs appear clause-finally in canonical **SOV** order (`SUBJ (OBJ) V`).

---

## 8. Derivation: Verbalization (`+ ʊ`) & Nominalization

Rive supports productive conversion between nouns and verbs (similar in spirit to Indonesian *makan* ↔ *makanan*):

### Noun → Verb (Verbalization: `+ ʊ`)
- **Rule:** Assuming a noun ends in a **vowel** (true of all `CV(V)` nouns), attaching **`ʊ`** (keybind `|u`) directly to the end of the noun turns it into a **verb** (`[noun]ʊ`).
  - *Pattern:* `[vowel-final noun] + ʊ` → verb meaning *"to do / use / become / produce [noun]"*.
  - *Lexicon entry:* `ʊ` (`|u`, `pos: "particle"`, slot `"post-noun"`).
- **Lexicon metadata:** Every vowel-final noun that can productively verbalize carries `"verbalizable": true` and `"verbalized_form": "<script>ʊ"` in `senses[].syntax` (and tag `"verbalizable"`).
- **Coinage rule:** Core nouns strictly follow **`CV(V)`** (`CV` or `CVV`) so every noun is consonant-initial and vowel-final, compatible with `+ ʊ` verbalization.

### Verb → Noun (Nominalization)
- Verbs marked `"nominalizable": true` in `senses[].syntax` (and tag `"nominalizable"`) can function as event/result nouns when placed in a noun slot (e.g., before case markers `ra`/`ʃ`/`h` or inside a Body–Head compound).

---

## 9. Extended Japanese-Inspired Particles & Compounds

### Extended Particles (`CV`)

| Particle | Keybind | Gloss | Japanese Analogue |
| :--- | :--- | :--- | :--- |
| `wʌ` | `w|_a` | Topic / contrast | *wa* (は) |
| `kʌ` | `k|_a` | From / since | *kara* (から) |
| `mʌ` | `m|_a` | Until / up to | *made* (まで) |
| `dɛ` | `d|e` | Only / just | *dake* (だけ) |
| `jɔ` | `y|o` | Than | *yori* (より) |
| `bʌ` | `b|_a` | If / when | *ba* (ば) |
| `kɛ` | `k|e` | Although / though | *kedo* (けど) |
| `jɛ` | `y|e` | Like / as if | *you* (よう) |
| `gʌ` | `g|_a` | About / around | *gurai* (ぐらい) |
| `jɑ` | `y_a` | And such (non-exhaustive) | *ya* (や) |
| `hɛ` | `h|e` | Toward | *e* (へ) |
| `nʌ` | `n|_a` | Not (negation) | *nai / nu* (ない) |
| `jʌ` | `y|_a` | Emphatic assertion | *yo* (よ) |
| `nɛ` | `n|e` | Confirmation (*isn't it?*) | *ne* (ね) |
| `nɔ` | `n|o` | Because / so | *node* (ので) |

### Productive Lego-Block Compounds

- **Interrogative + `tʌ` (*ka*) → Indefinite (*some-*):** `vʌ/tʌ` (*someone*), `ʋʌ/tʌ` (*something*), `hɪ/tʌ` (*somewhere*), `he/tʌ` (*sometime*), `vɛ/tʌ` (*some one*), `jʌ/tʌ` (*for some reason*), `hʌ/tʌ` (*somehow*).
- **Interrogative + `tɔ` (*mo*) → Universal (*every-/any-*):** `vʌ/tɔ` (*everyone*), `ʋʌ/tɔ` (*everything*), `hɪ/tɔ` (*everywhere*), `he/tɔ` (*always*), `vɛ/tɔ` (*every one*), `hʌ/tɔ` (*however*).
- **Interrogative + `tɔ` + `nʌ` (*mo + nai*) → Negative (*no-*):** `vʌ/tɔnʌ` (*no one*), `ʋʌ/tɔnʌ` (*nothing*), `hɪ/tɔnʌ` (*nowhere*), `he/tɔnʌ` (*never*).
- **Particle + Particle Conjunctions:** `setɔ` (*but / even* — *demo*), `bʌtɔ` (*even if* — *temo*), `bʌnʌ` (*unless / if not*), `tʌtɔ` (*maybe / perhaps* — *kamo*), `netʌ` (*such as* — *toka*), `hn` (*despite / even though* — *noni*), `hse` (*since / because* — *node*), `zɔsetɔ` (*even so / nevertheless* — *sore demo*).



