use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use eframe::egui::{self, Color32, CornerRadius, Mesh, Pos2, Rect, Stroke, Ui};
use glpyher::model::Project;
use glpyher::preview::layout_preview_text;
use glpyher::storage::ProjectStore;
use glpyher::svg::{resolve_glyph_geometry, ResolvedGlyphGeometry};

/// Live RavenScript preview renderer backed by Glpyher's SVG glyph + anchor layout engine.
///
/// Unlike Glpyher's editor, this strips all ASCII/Lemma custom mappings and fetches glyphs
/// directly from the entry's IPA string.
pub struct ScriptPreview {
    project: Option<Project>,
    load_error: Option<String>,
    geom_cache: HashMap<String, Option<Arc<ResolvedGlyphGeometry>>>,
}

impl Default for ScriptPreview {
    fn default() -> Self {
        Self::load()
    }
}

impl ScriptPreview {
    pub fn load() -> Self {
        let path = resolve_asset_path("assets/raven.glpyher");
        match ProjectStore::load(&path) {
            Ok(mut project) => {
                strip_lemma_mappings_keep_ipa(&mut project);
                Self {
                    project: Some(project),
                    load_error: None,
                    geom_cache: HashMap::new(),
                }
            }
            Err(err) => Self {
                project: None,
                load_error: Some(format!("Failed to load {}: {err}", path.display())),
                geom_cache: HashMap::new(),
            },
        }
    }

    /// Renders a composed RavenScript preview matching `TextEdit` sizing, with centered glyphs.
    pub fn show_with_size(
        &mut self,
        ui: &mut Ui,
        text: &str,
        width: f32,
        height: f32,
        font_size_px: f32,
        empty_hint: &str,
    ) {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
        let painter = ui.painter_at(rect);

        let bg_col = crate::ui::theme::BG_VOID;
        let fg_col = crate::ui::theme::ACCENT_WHITE;
        let border_stroke = ui.visuals().widgets.inactive.bg_stroke;
        let corner = ui.visuals().widgets.inactive.corner_radius;

        painter.rect_filled(rect, corner, bg_col);
        painter.rect_stroke(rect, corner, border_stroke, egui::StrokeKind::Inside);

        let Some(project) = &self.project else {
            let msg = self
                .load_error
                .as_deref()
                .unwrap_or("RavenScript project not loaded");
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                msg,
                egui::FontId::proportional(11.0),
                Color32::from_rgb(230, 170, 70),
            );
            return;
        };

        let cleaned_ipa = clean_ipa_for_preview(text);
        if cleaned_ipa.is_empty() {
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                empty_hint,
                egui::FontId::proportional(11.5),
                ui.visuals().weak_text_color(),
            );
            return;
        }

        let layout = layout_preview_text(project, &cleaned_ipa, 0.0, 1.2);
        let base_scale = font_size_px / project.metrics.units_per_em.max(100) as f32;

        // First pass: compute raw bounds in font units (Y-up) to auto-fit and center inside `rect`.
        let mut min_x = f32::INFINITY;
        let mut max_x = f32::NEG_INFINITY;
        let mut min_y = f32::INFINITY;
        let mut max_y = f32::NEG_INFINITY;

        for item in &layout.items {
            if let Some(gid) = &item.glyph_id {
                let geom_opt = self.geom_cache.entry(gid.clone()).or_insert_with(|| {
                    project
                        .glyph_by_id(gid)
                        .and_then(|glyph| resolve_glyph_geometry(glyph, &project.metrics).ok())
                        .map(Arc::new)
                });
                if let Some(geom) = geom_opt.as_ref() {
                    for &[vx, vy] in &geom.mesh.vertices {
                        let gx = item.x + vx;
                        let gy = item.y + vy;
                        min_x = min_x.min(gx);
                        max_x = max_x.max(gx);
                        min_y = min_y.min(gy);
                        max_y = max_y.max(gy);
                    }
                }
            } else if item.missing_char.is_some() {
                min_x = min_x.min(item.x);
                max_x = max_x.max(item.x + item.advance);
                min_y = min_y.min(item.y);
                max_y = max_y.max(item.y + project.metrics.cap_height);
            }
        }

        if !min_x.is_finite() {
            return;
        }

        let raw_w = (max_x - min_x).max(1.0);
        let raw_h = (max_y - min_y).max(1.0);
        let pad_x = 10.0;
        let pad_y = 4.0;
        let fit_scale = ((rect.width() - pad_x) / raw_w).min((rect.height() - pad_y) / raw_h);
        let scale = base_scale.min(fit_scale);

        let content_cx = (min_x + max_x) * 0.5;
        let content_cy = (min_y + max_y) * 0.5;
        let rect_center = rect.center();

        for item in &layout.items {
            if let Some(gid) = &item.glyph_id {
                if let Some(Some(geom)) = self.geom_cache.get(gid) {
                    if !geom.mesh.is_empty() {
                        let mut mesh = Mesh::default();
                        for &[vx, vy] in &geom.mesh.vertices {
                            let sx = rect_center.x + (item.x + vx - content_cx) * scale;
                            let sy = rect_center.y - (item.y + vy - content_cy) * scale;
                            mesh.colored_vertex(Pos2::new(sx, sy), fg_col);
                        }
                        mesh.indices = geom.mesh.indices.clone();
                        painter.add(egui::Shape::mesh(mesh));
                    }
                }
            } else if let Some(ch) = item.missing_char {
                let warn_col = Color32::from_rgb(230, 170, 70);
                let x0 = rect_center.x + (item.x - content_cx) * scale + 1.0;
                let x1 = rect_center.x + (item.x + item.advance - content_cx) * scale - 1.0;
                let y0 = rect_center.y - (item.y + project.metrics.cap_height - content_cy) * scale;
                let y1 = rect_center.y - (item.y - content_cy) * scale;
                let box_rect = Rect::from_min_max(Pos2::new(x0, y0), Pos2::new(x1, y1));
                painter.rect_stroke(
                    box_rect,
                    CornerRadius::ZERO,
                    Stroke::new(1.0, warn_col),
                    egui::StrokeKind::Inside,
                );
                painter.text(
                    box_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    ch.to_string(),
                    egui::FontId::monospace(10.0),
                    warn_col,
                );
            }
        }
    }
}

/// Strips Glpyher's ASCII/Lemma mappings so `layout_preview_text` matches directly from IPA.
fn strip_lemma_mappings_keep_ipa(project: &mut Project) {
    for comp in &mut project.compositions {
        comp.output_mapping.clear();
    }

    for glyph in &mut project.glyphs {
        glyph.custom_mapping = None;
        glyph.aliases.clear();

        if glyph.name == "y-vowel" {
            // In IPA, `y` is the close front rounded vowel `/y/`.
            glyph.custom_mapping = Some("y".to_string());
        } else if glyph.name == "y" {
            // In Glpyher's Raven project, `y` was mapped to ASCII `y` for `/j/`.
            // Clear its codepoint so IPA `y` resolves to `y-vowel` and IPA `j` resolves to `j`.
            glyph.unicode_codepoint = None;
        } else if glyph.name.chars().count() > 1 {
            // Multi-character IPA affricates such as `tʃ`, `dʒ`, `tɕ`.
            glyph.custom_mapping = Some(glyph.name.clone());
        }
    }
}

/// Removes outermost IPA delimiters and suprasegmentals (`ˈ`, `ˌ`, `.`), preserving pitch accents.
pub fn clean_ipa_for_preview(ipa: &str) -> String {
    crate::phonology::strip_ipa_delimiters(ipa)
}

fn resolve_asset_path(relative_path: &str) -> PathBuf {
    let direct = Path::new(relative_path);
    if direct.exists() {
        return direct.to_path_buf();
    }
    if let Ok(exe) = std::env::current_exe() {
        let mut dir = exe.parent();
        while let Some(d) = dir {
            let candidate = d.join(relative_path);
            if candidate.exists() {
                return candidate;
            }
            dir = d.parent();
        }
    }
    let manifest_candidate = Path::new(env!("CARGO_MANIFEST_DIR")).join(relative_path);
    if manifest_candidate.exists() {
        return manifest_candidate;
    }
    direct.to_path_buf()
}

#[cfg(test)]
mod tests {
    use super::*;
    use glpyher::mapping::{tokenize_text, TextToken};

    #[test]
    fn clean_ipa_strips_delimiters_and_stress() {
        assert_eq!(clean_ipa_for_preview("/ˈko.ɾa/"), "koɾa");
        assert_eq!(clean_ipa_for_preview("/ŋy ɛq tʃyɛ/"), "ŋy ɛq tʃyɛ");
        assert_eq!(clean_ipa_for_preview("/ba//"), "ba/");
        assert_eq!(clean_ipa_for_preview("/b/ b, b\\ b` b:/"), "b/ b, b\\ b` b:");
    }

    #[test]
    fn preview_maps_directly_from_ipa_without_lemma_mapping() {
        let preview = ScriptPreview::load();
        let project = preview
            .project
            .as_ref()
            .expect("assets/raven.glpyher should load");

        // Multi-char IPA affricate `tʃ` and vowel `y` should resolve to glyphs, not unmapped chars.
        let tokens = tokenize_text(project, "tʃyɛ");
        assert_eq!(tokens.len(), 3);
        assert!(tokens.iter().all(|t| matches!(t, TextToken::Glyph(_))));

        // Pitch accent characters resolve directly to glyph tokens and attach to base consonants.
        let pitch_tokens = tokenize_text(project, "b/ b, b\\ b` b:");
        assert!(pitch_tokens
            .iter()
            .filter(|t| !matches!(t, TextToken::Unmapped(' ')))
            .all(|t| matches!(t, TextToken::Glyph(_))));

        let pitch_layout = layout_preview_text(project, "ba/", 0.0, 1.2);
        assert_eq!(pitch_layout.items.len(), 3);
        assert!(pitch_layout.items[1].is_mark);
        assert!(pitch_layout.items[2].is_mark);

        // Glpyher's old ASCII lemma mapping `e|` must NOT map as a single glyph.
        let old_mapping_tokens = tokenize_text(project, "e|");
        assert!(matches!(old_mapping_tokens.as_slice(), [TextToken::Glyph(_), TextToken::Unmapped('|')]));

        // Verify layout + geometry resolution produces non-empty meshes for `koɾa`.
        let layout = layout_preview_text(project, "koɾa", 0.0, 1.2);
        assert_eq!(layout.items.len(), 4);
        for item in &layout.items {
            let gid = item.glyph_id.as_ref().expect("glyph id");
            let glyph = project.glyph_by_id(gid).expect("glyph exists");
            let geom = resolve_glyph_geometry(glyph, &project.metrics).expect("geometry resolves");
            assert!(!geom.mesh.vertices.is_empty(), "mesh for {gid} should not be empty");
        }
    }

    #[test]
    fn all_61_glyphs_resolve_cleanly() {
        let preview = ScriptPreview::load();
        let project = preview
            .project
            .as_ref()
            .expect("assets/raven.glpyher should load");
        assert_eq!(project.glyphs.len(), 61);
        for glyph in &project.glyphs {
            let geom = resolve_glyph_geometry(glyph, &project.metrics)
                .unwrap_or_else(|e| panic!("glyph {} failed geometry: {e}", glyph.name));
            assert!(
                !geom.mesh.vertices.is_empty(),
                "glyph {} mesh should not be empty",
                glyph.name
            );
            assert!(
                !geom.font_bbox.is_empty(),
                "glyph {} bbox should not be empty",
                glyph.name
            );
        }
    }

    #[test]
    #[ignore = "Regenerates assets/RavenScript.{ttf,otf,woff2} via glpyher + fontmake"]
    fn rebuild_ravenscript_fonts_from_assets() {
        use glpyher::export::{export_project_fonts, ExportConfig, ExportFormat};

        let path = resolve_asset_path("assets/raven.glpyher");
        let project = ProjectStore::load(&path).expect("load raven.glpyher");
        let cfg = ExportConfig {
            output_dir: PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets"),
            base_name: "RavenScript".to_string(),
            formats: vec![ExportFormat::Ttf, ExportFormat::Otf, ExportFormat::Woff2],
        };
        let res = export_project_fonts(&project, &cfg).expect("font export succeeds");
        for report in &res.reports {
            assert!(report.is_valid(), "invalid font export: {:?}", report.errors);
        }
    }
}
