use model_f::{
    panel::{self, View},
    params::ModelFParams,
    presets,
};

fn main() {
    let directory = std::env::args_os().nth(1).map(std::path::PathBuf::from)
        .unwrap_or_else(|| "docs/model-f".into());
    std::fs::create_dir_all(&directory).expect("preview directory");
    let params = ModelFParams::dmini_defaults();
    let mut view = View {
        name: "Init — Model F".into(),
        category: "Init".into(),
        filter: "Bass".into(),
        save_name: "My first sound".into(),
        rows: presets::factory().into_iter().filter(|preset| preset.category == "Bass").collect(),
        ..View::default()
    };
    for name in ["panel", "modulators", "browser", "save", "about"] {
        view.envelope = name == "modulators";
        view.browser = name == "browser";
        view.save = name == "save";
        view.about = name == "about";
        let svg = panel::svg(&params, &view);
        std::fs::write(directory.join(format!("{name}.svg")), &svg).expect("SVG preview");
        panel::render(&svg, panel::W, panel::H)
            .expect("render panel")
            .save_png(directory.join(format!("{name}.png")))
            .expect("PNG preview");
    }
}
