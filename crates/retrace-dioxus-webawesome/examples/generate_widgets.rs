//! Generate the widgets' code from their mappings.
//!
//! Run it with `cargo run -p retrace-dioxus-webawesome --example generate_widgets` after
//! changing a mapping, or adding or removing one.
//!
//! Each mapping, `mappings/<module>.yml`, describes how a widget renders its elements
//! as a Web Awesome component (see [`WidgetMapping`](retrace_dioxus::WidgetMapping)).
//! This removes the `src/mapped` folder, and generates it again: the widget's module,
//! `src/mapped/<module>.rs`, from each mapping, with [`generate_widget`], and
//! `src/mapped/mod.rs`, which declares them, re-exports everything in them, and
//! registers them all, with [`generate_widgets_module`].  It formats each file with
//! `rustfmt`.  The crate re-exports everything in `mapped`, and registers its widgets in
//! `register_widgets`, so a new mapping needs nothing more.

use std::error::Error;
use std::fs;
use std::path::Path;
use std::process::Command;

use retrace_dioxus::{generate_widget, generate_widgets_module};

/// The function of this crate that installs what a widget is made of: a Web Awesome
/// component's module.
const INSTALL_FN: &str = "crate::assets::install_component";

fn main() -> Result<(), Box<dyn Error>> {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut mappings: Vec<_> = fs::read_dir(crate_dir.join("mappings"))?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<_, _>>()?;
    mappings.retain(|path| path.extension().is_some_and(|ext| ext == "yml"));
    mappings.sort();

    // Generate everything before touching the folder, so that a bad mapping leaves it as
    // it was.
    let mut files = Vec::new();
    let mut modules = Vec::new();
    for mapping in &mappings {
        let module = mapping
            .file_stem()
            .and_then(|stem| stem.to_str())
            .ok_or_else(|| format!("{} has no usable name", mapping.display()))?;
        let source = generate_widget(&fs::read_to_string(mapping)?, module, INSTALL_FN)?;
        files.push((format!("{module}.rs"), source));
        modules.push(module);
    }
    files.push(("mod.rs".to_owned(), generate_widgets_module(&modules)?));

    let mapped = crate_dir.join("src/mapped");
    if mapped.exists() {
        fs::remove_dir_all(&mapped)?;
    }
    fs::create_dir_all(&mapped)?;
    for (name, source) in &files {
        let target = mapped.join(name);
        fs::write(&target, source)?;
        let status = Command::new("rustfmt")
            .args(["--edition", "2024"])
            .arg(&target)
            .status()?;
        if !status.success() {
            return Err(format!("rustfmt failed on {}: {status}", target.display()).into());
        }
    }
    println!(
        "Generated {} widgets from {} into {}",
        modules.len(),
        crate_dir.join("mappings").display(),
        mapped.display()
    );
    Ok(())
}
