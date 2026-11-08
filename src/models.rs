use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// Report of lexicon entries whose normalized IPA or glosses collide.
#[derive(Debug, Clone, Default)]
pub struct CollisionReport {
    /// `(normalized_ipa, entry_indices)` for every IPA shared by 2+ entries.
    pub ipa_groups: Vec<(String, Vec<usize>)>,
    /// `(normalized_gloss, entry_indices)` for every gloss shared by 2+ entries.
    pub gloss_groups: Vec<(String, Vec<usize>)>,
    /// Per-entry IPA conflicts: `entry_idx -> Vec<(normalized_ipa, other_entry_indices)>`.
    pub entry_ipa: HashMap<usize, Vec<(String, Vec<usize>)>>,
    /// Per-entry gloss conflicts: `entry_idx -> Vec<(normalized_gloss, other_entry_indices)>`.
    pub entry_gloss: HashMap<usize, Vec<(String, Vec<usize>)>>,
}

impl CollisionReport {
    pub fn has_any(&self) -> bool {
        !self.ipa_groups.is_empty() || !self.gloss_groups.is_empty()
    }

    pub fn has_collision(&self, idx: usize) -> bool {
        self.entry_ipa.contains_key(&idx) || self.entry_gloss.contains_key(&idx)
    }

    pub fn has_ipa_collision(&self, idx: usize) -> bool {
        self.entry_ipa.contains_key(&idx)
    }

    pub fn has_gloss_collision(&self, idx: usize) -> bool {
        self.entry_gloss.contains_key(&idx)
    }

    pub fn total_groups(&self) -> usize {
        self.ipa_groups.len() + self.gloss_groups.len()
    }
}

/// Normalizes an IPA string by trimming whitespace and stripping one outer pair of `/` or `[...]`.
pub fn normalize_ipa(raw: &str) -> String {
    let s = raw.trim();
    let inner = if let Some(rest) = s.strip_prefix('/').and_then(|r| r.strip_suffix('/')) {
        rest
    } else if let Some(rest) = s.strip_prefix('[').and_then(|r| r.strip_suffix(']')) {
        rest
    } else {
        s
    };
    let trimmed = inner.trim();
    if trimmed == "∅" {
        String::new()
    } else {
        trimmed.to_string()
    }
}

/// Extracts normalized gloss keys from a sense's gloss string (e.g. `"be / exist"` -> `["be", "exist"]`).
pub fn extract_gloss_keys(raw: &str) -> Vec<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    let mut keys = BTreeSet::new();
    // If gloss has parentheticals like "1SG (I / me)", extract inside parens as well as outer.
    let cleaned = trimmed.to_lowercase();
    for part in cleaned.split('/') {
        let p = part.trim().trim_matches(|c| c == '(' || c == ')').trim();
        if !p.is_empty() {
            keys.insert(p.to_string());
        }
    }
    if keys.is_empty() {
        keys.insert(cleaned);
    }
    keys.into_iter().collect()
}

/// Root dictionary document matching `example.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dictionary {
    pub meta: Meta,
    #[serde(default)]
    pub lexicon: Vec<LexiconEntry>,
}

impl Dictionary {
    pub fn new(language: impl Into<String>) -> Self {
        Self {
            meta: Meta::new(language),
            lexicon: Vec::new(),
        }
    }

    /// Generates the next sequential `lex_XXXX` ID that does not collide with existing entries.
    pub fn next_id(&self) -> String {
        let max_num = self
            .lexicon
            .iter()
            .filter_map(|e| e.id.strip_prefix("lex_")?.parse::<u32>().ok())
            .max()
            .unwrap_or(0);
        format!("lex_{:04}", max_num + 1)
    }

    pub fn add_entry(&mut self, mut entry: LexiconEntry) -> usize {
        if entry.id.trim().is_empty() {
            entry.id = self.next_id();
        }
        self.lexicon.push(entry);
        self.touch();
        self.lexicon.len() - 1
    }

    pub fn remove_entry(&mut self, index: usize) -> Option<LexiconEntry> {
        if index < self.lexicon.len() {
            let removed = self.lexicon.remove(index);
            self.touch();
            Some(removed)
        } else {
            None
        }
    }

    pub fn touch(&mut self) {
        self.meta.updated_at = chrono::Local::now().format("%Y-%m-%d").to_string();
    }

    /// Returns indices of entries matching a search query (lemma, gloss, id, or tags).
    pub fn filter_indices(&self, query: &str, pos_filter: &str) -> Vec<usize> {
        let q = query.trim().to_lowercase();
        self.lexicon
            .iter()
            .enumerate()
            .filter(|(_, entry)| {
                let pos_ok = pos_filter == "all"
                    || entry.senses.iter().any(|s| s.pos.eq_ignore_ascii_case(pos_filter));
                if !pos_ok {
                    return false;
                }
                if q.is_empty() {
                    return true;
                }
                entry.id.to_lowercase().contains(&q)
                    || entry.lemma.to_lowercase().contains(&q)
                    || entry.script.to_lowercase().contains(&q)
                    || entry.tags.iter().any(|t| t.to_lowercase().contains(&q))
                    || entry.senses.iter().any(|s| {
                        s.gloss.to_lowercase().contains(&q)
                            || s.definition.to_lowercase().contains(&q)
                    })
            })
            .map(|(i, _)| i)
            .collect()
    }

    /// Detects entries that share the same normalized IPA or the same normalized gloss key.
    pub fn detect_collisions(&self) -> CollisionReport {
        let mut by_ipa: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        let mut by_gloss: BTreeMap<String, Vec<usize>> = BTreeMap::new();

        for (idx, entry) in self.lexicon.iter().enumerate() {
            let norm_ipa = normalize_ipa(&entry.ipa);
            if !norm_ipa.is_empty() {
                by_ipa.entry(norm_ipa).or_default().push(idx);
            }

            let mut entry_gloss_keys: HashSet<String> = HashSet::new();
            for sense in &entry.senses {
                for key in extract_gloss_keys(&sense.gloss) {
                    entry_gloss_keys.insert(key);
                }
            }
            for key in entry_gloss_keys {
                by_gloss.entry(key).or_default().push(idx);
            }
        }

        let mut report = CollisionReport::default();

        for (ipa, indices) in by_ipa {
            if indices.len() >= 2 {
                for &idx in &indices {
                    let others: Vec<usize> =
                        indices.iter().copied().filter(|&o| o != idx).collect();
                    report
                        .entry_ipa
                        .entry(idx)
                        .or_default()
                        .push((ipa.clone(), others));
                }
                report.ipa_groups.push((ipa, indices));
            }
        }

        for (gloss, indices) in by_gloss {
            if indices.len() >= 2 {
                for &idx in &indices {
                    let others: Vec<usize> =
                        indices.iter().copied().filter(|&o| o != idx).collect();
                    report
                        .entry_gloss
                        .entry(idx)
                        .or_default()
                        .push((gloss.clone(), others));
                }
                report.gloss_groups.push((gloss, indices));
            }
        }

        report
    }

    /// Exports a compact token-efficient representation suitable for LLM prompts.
    pub fn to_llm_compact(&self) -> String {
        let mut out = format!("# {} Lexicon ({} entries)\n", self.meta.language, self.lexicon.len());
        for entry in &self.lexicon {
            for sense in &entry.senses {
                let syntax_str = sense.syntax.compact_summary();
                let ex = sense
                    .examples
                    .first()
                    .map(|e| format!(" | ex: \"{}\" ({})", e.conlang, e.translation))
                    .unwrap_or_default();
                out.push_str(&format!(
                    "{} [{}] ({}) \"{}\"{}{}\n",
                    entry.lemma, entry.id, sense.pos, sense.gloss, syntax_str, ex
                ));
            }
        }
        out
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Meta {
    pub language: String,
    pub schema_version: String,
    pub updated_at: String,
}

impl Meta {
    pub fn new(language: impl Into<String>) -> Self {
        Self {
            language: language.into(),
            schema_version: "1.0.0".to_string(),
            updated_at: chrono::Local::now().format("%Y-%m-%d").to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LexiconEntry {
    pub id: String,
    pub lemma: String,
    #[serde(default)]
    pub script: String,
    #[serde(default)]
    pub ipa: String,
    #[serde(default)]
    pub components: Vec<String>,
    #[serde(default)]
    pub senses: Vec<Sense>,
    #[serde(default)]
    pub etymology: Etymology,
    #[serde(default)]
    pub tags: Vec<String>,
}

impl LexiconEntry {
    pub fn new_blank(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            lemma: String::new(),
            script: String::new(),
            ipa: String::new(),
            components: Vec::new(),
            senses: vec![Sense::new_blank()],
            etymology: Etymology::default(),
            tags: Vec::new(),
        }
    }

    pub fn primary_gloss(&self) -> &str {
        self.senses
            .first()
            .map(|s| s.gloss.as_str())
            .filter(|g| !g.is_empty())
            .unwrap_or("(no gloss)")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sense {
    pub pos: String,
    pub gloss: String,
    #[serde(default)]
    pub definition: String,
    #[serde(default)]
    pub syntax: SyntaxRule,
    #[serde(default)]
    pub domain: String,
    #[serde(default)]
    pub register: String,
    #[serde(default)]
    pub examples: Vec<Example>,
}

impl Sense {
    pub fn new_blank() -> Self {
        Self {
            pos: "noun".to_string(),
            gloss: String::new(),
            definition: String::new(),
            syntax: SyntaxRule::default(),
            domain: "general".to_string(),
            register: "neutral".to_string(),
            examples: vec![Example::new_blank()],
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SyntaxRule {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_modify: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub classifier: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slot: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pattern: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frame: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transitivity: Option<String>,
    /// Preserves any additional custom syntax keys from JSON.
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

impl SyntaxRule {
    pub fn compact_summary(&self) -> String {
        let mut parts = Vec::new();
        if let Some(frame) = &self.frame {
            if !frame.is_empty() {
                parts.push(format!("frame:{}", frame));
            }
        }
        if let Some(slot) = &self.slot {
            if !slot.is_empty() {
                parts.push(format!("slot:{}", slot));
            }
        }
        if let Some(pattern) = &self.pattern {
            if !pattern.is_empty() {
                parts.push(format!("pat:{}", pattern));
            }
        }
        if let Some(cls) = &self.classifier {
            if !cls.is_empty() {
                parts.push(format!("clf:{}", cls));
            }
        }
        if parts.is_empty() {
            String::new()
        } else {
            format!(" {{{}}}", parts.join(", "))
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Example {
    #[serde(default)]
    pub conlang: String,
    #[serde(default)]
    pub ipa: String,
    #[serde(default)]
    pub gloss_line: String,
    #[serde(default)]
    pub translation: String,
}

impl Example {
    pub fn new_blank() -> Self {
        Self::default()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Etymology {
    #[serde(default = "default_origin")]
    pub origin: String,
    #[serde(default)]
    pub derived_from: Vec<String>,
    #[serde(default)]
    pub notes: String,
}

fn default_origin() -> String {
    "a_priori".to_string()
}

impl Default for Etymology {
    fn default() -> Self {
        Self {
            origin: default_origin(),
            derived_from: Vec::new(),
            notes: String::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_next_id_and_filter() {
        let mut dict = Dictionary::new("Rive");
        assert_eq!(dict.next_id(), "lex_0001");

        let mut entry = LexiconEntry::new_blank(dict.next_id());
        entry.lemma = "kora".to_string();
        entry.senses[0].gloss = "water".to_string();
        entry.tags = vec!["core".to_string()];
        dict.add_entry(entry);

        assert_eq!(dict.next_id(), "lex_0002");
        assert_eq!(dict.filter_indices("wat", "all"), vec![0]);
        assert_eq!(dict.filter_indices("wat", "verb"), Vec::<usize>::new());
    }

    #[test]
    fn test_detect_collisions_ipa_and_gloss() {
        let mut dict = Dictionary::new("Rive");

        let mut e1 = LexiconEntry::new_blank("lex_0001");
        e1.ipa = "/ta/".to_string();
        e1.senses[0].gloss = "eat / consume".to_string();

        let mut e2 = LexiconEntry::new_blank("lex_0002");
        e2.ipa = "/ta/".to_string();
        e2.senses[0].gloss = "hit".to_string();

        let mut e3 = LexiconEntry::new_blank("lex_0003");
        e3.ipa = "/mi/".to_string();
        e3.senses[0].gloss = "eat".to_string();

        dict.add_entry(e1);
        dict.add_entry(e2);
        dict.add_entry(e3);

        let report = dict.detect_collisions();
        assert_eq!(report.ipa_groups.len(), 1);
        assert_eq!(report.ipa_groups[0], ("ta".to_string(), vec![0, 1]));
        assert_eq!(report.gloss_groups.len(), 1);
        assert_eq!(report.gloss_groups[0], ("eat".to_string(), vec![0, 2]));
        assert!(report.has_ipa_collision(0));
        assert!(report.has_gloss_collision(0));
        assert!(report.has_ipa_collision(1));
        assert!(!report.has_gloss_collision(1));
        assert!(!report.has_ipa_collision(2));
        assert!(report.has_gloss_collision(2));
    }
}
