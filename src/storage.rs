use crate::models::Dictionary;
use std::fs;
use std::path::{Path, PathBuf};

/// Encapsulates file I/O and path management for `Dictionary` JSON files.
pub struct DictionaryRepository {
    current_path: Option<PathBuf>,
}

impl DictionaryRepository {
    pub fn new(initial_path: Option<PathBuf>) -> Self {
        Self {
            current_path: initial_path,
        }
    }

    pub fn current_path(&self) -> Option<&Path> {
        self.current_path.as_deref()
    }

    pub fn load(&mut self, path: impl AsRef<Path>) -> Result<Dictionary, String> {
        let path_ref = path.as_ref();
        let raw = fs::read_to_string(path_ref)
            .map_err(|e| format!("Failed to read '{}': {}", path_ref.display(), e))?;
        let dict: Dictionary = serde_json::from_str(&raw)
            .map_err(|e| format!("Invalid JSON in '{}': {}", path_ref.display(), e))?;
        self.current_path = Some(path_ref.to_path_buf());
        Ok(dict)
    }

    pub fn save(&mut self, dict: &mut Dictionary) -> Result<PathBuf, String> {
        let path = self
            .current_path
            .clone()
            .ok_or_else(|| "No file path selected. Use Save As first.".to_string())?;
        self.save_as(dict, &path)?;
        Ok(path)
    }

    pub fn save_as(&mut self, dict: &mut Dictionary, path: impl AsRef<Path>) -> Result<(), String> {
        let path_ref = path.as_ref();
        dict.touch();
        let json = serde_json::to_string_pretty(dict)
            .map_err(|e| format!("Failed to serialize dictionary: {}", e))?;
        fs::write(path_ref, json)
            .map_err(|e| format!("Failed to write '{}': {}", path_ref.display(), e))?;
        self.current_path = Some(path_ref.to_path_buf());
        Ok(())
    }
}
