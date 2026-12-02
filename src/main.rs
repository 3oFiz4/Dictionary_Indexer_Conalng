mod app;
mod audio;
mod models;
mod phonology;
mod storage;
mod ui;

use app::DictionaryApp;
use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1100.0, 740.0])
            .with_title("Conlang Dictionary Indexer"),
        ..Default::default()
    };

    eframe::run_native(
        "Conlang Dictionary Indexer",
        options,
        Box::new(|cc| {
            configure_ipa_fonts(&cc.egui_ctx);
            ui::theme::configure_theme(&cc.egui_ctx);
            Ok(Box::new(DictionaryApp::new(cc)))
        }),
    )
}

/// Loads Glpyher's `RavenScript.ttf` and Windows system fonts with full IPA Unicode coverage.
fn configure_ipa_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();

    fonts.font_data.insert(
        "raven_script".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/RavenScript.ttf")).into(),
    );

    let mut raven_family = vec!["raven_script".to_owned()];
    if let Some(prop) = fonts.families.get(&egui::FontFamily::Proportional) {
        raven_family.extend(prop.iter().cloned());
    }

    let candidates = [
        ("lucida_unicode", r"C:\Windows\Fonts\l_10646.ttf"),
        ("segoe_ui", r"C:\Windows\Fonts\segoeui.ttf"),
    ];

    for (name, path) in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert(name.to_owned(), egui::FontData::from_owned(bytes).into());

            if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
                family.insert(0, name.to_owned());
            }
            if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
                family.push(name.to_owned());
            }
            raven_family.push(name.to_owned());
        }
    }

    fonts
        .families
        .insert(egui::FontFamily::Name("RavenScript".into()), raven_family);

    ctx.set_fonts(fonts);
}
