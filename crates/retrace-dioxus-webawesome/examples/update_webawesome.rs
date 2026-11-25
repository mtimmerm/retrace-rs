//! Vendor the parts of Web Awesome that the widgets use into the crate, and the icons.
//!
//! Run it with `cargo run -p retrace-dioxus-webawesome --example update_webawesome`
//! after adding a widget or a vendored icon, or after changing `WEBAWESOME_VERSION` to
//! update Web Awesome (and `FONTAWESOME_VERSION` to the version of Font Awesome it
//! uses).
//!
//! It collects what [`register_widgets`] installs from the vendored folder, with an
//! implementation of [`DioxusAppRegistration`] of its own: the theme, and the module of
//! each component that a widget is made of.  (The crate's own stylesheet and script, which
//! it installs too, aren't Web Awesome's.)  Then it downloads Web Awesome's npm package (with the
//! system's `curl` and `tar`), and replaces `vendor/webawesome` with those files from its
//! browser build, every file they import, and Web Awesome's license.
//!
//! Then it downloads Font Awesome Free's npm package, and replaces `vendor/icons` with
//! the SVG file of each of the [`VENDORED_ICONS`], named for the icon, and Font
//! Awesome's license.
//!
//! It must be run with `cargo run`, which is when the widgets install their files from
//! the vendored folder in the crate's directory: that is how it finds which files they
//! are.

use std::collections::BTreeSet;
use std::error::Error;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

use retrace_dioxus::{DioxusAppRegistration, DioxusRetraceRenderer};
use retrace_dioxus_webawesome::{
    FONTAWESOME_VERSION, VENDORED_ICONS, WEBAWESOME_VERSION, icons_base_url, register_widgets,
    webawesome_base_url,
};

/// Collects the URLs of the stylesheets and scripts that the widgets install, and
/// ignores their renderers.
#[derive(Default)]
struct Requirements {
    urls: Vec<String>,
}

impl DioxusAppRegistration for Requirements {
    fn register(&mut self, _iface: &str, _style: &str, _renderer: DioxusRetraceRenderer) {}

    fn install_stylesheet(&mut self, href: &str) {
        self.urls.push(href.to_owned());
    }

    fn install_script(&mut self, src: &str, _module: bool) {
        self.urls.push(src.to_owned());
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    // What the widgets install: their URLs are paths in the vendored folder.
    let mut requirements = Requirements::default();
    register_widgets(&mut requirements);
    let vendor_dir = PathBuf::from(webawesome_base_url());
    let icons_dir = PathBuf::from(icons_base_url());
    if !vendor_dir.ends_with("vendor/webawesome")
        || !vendor_dir.is_absolute()
        || !icons_dir.ends_with("vendor/icons")
    {
        return Err(format!(
            "the widgets' files aren't installed from the vendored folder, but from {}: \
             run this with `cargo run`",
            vendor_dir.display()
        )
        .into());
    }
    let required: Vec<PathBuf> = requirements
        .urls
        .iter()
        .filter_map(|url| Path::new(url).strip_prefix(&vendor_dir).ok())
        .map(Path::to_path_buf)
        .collect();

    // Web Awesome's package, unpacked in a directory of its own.
    let work_dir = std::env::temp_dir().join(format!(
        "retrace-webawesome-{WEBAWESOME_VERSION}-{}",
        std::process::id()
    ));
    fs::create_dir_all(&work_dir)?;
    let result = vendor(&work_dir, &vendor_dir, &required)
        .and_then(|()| vendor_icons(&work_dir, &icons_dir));
    fs::remove_dir_all(&work_dir)?;
    result
}

/// Download Font Awesome Free's package into `work_dir`, and replace `icons_dir` with the
/// SVG file of each of the vendored icons, named for the icon, and Font Awesome's
/// license.
fn vendor_icons(work_dir: &Path, icons_dir: &Path) -> Result<(), Box<dyn Error>> {
    let package = unpack(
        &format!(
            "https://registry.npmjs.org/@fortawesome/fontawesome-free/-/\
             fontawesome-free-{FONTAWESOME_VERSION}.tgz"
        ),
        &work_dir.join("fontawesome"),
    )?;
    if icons_dir.exists() {
        fs::remove_dir_all(icons_dir)?;
    }
    fs::create_dir_all(icons_dir)?;
    let mut bytes = 0;
    for (name, folder) in VENDORED_ICONS {
        let from = package.join(format!("svgs/{folder}/{name}.svg"));
        if !from.is_file() {
            return Err(format!("Font Awesome Free has no {folder} icon {name}").into());
        }
        bytes += fs::copy(from, icons_dir.join(format!("{name}.svg")))?;
    }
    fs::copy(package.join("LICENSE.txt"), icons_dir.join("LICENSE.txt"))?;
    println!(
        "Vendored {} icons of Font Awesome Free {FONTAWESOME_VERSION} ({} KB) into {}",
        VENDORED_ICONS.len(),
        bytes / 1024,
        icons_dir.display()
    );
    Ok(())
}

/// Download the npm package at `url`, and unpack it into the new directory `into`: the
/// path of the package's files.
fn unpack(url: &str, into: &Path) -> Result<PathBuf, Box<dyn Error>> {
    fs::create_dir_all(into)?;
    let archive = into.join("package.tgz");
    run(Command::new("curl")
        .args(["-sSfL", url, "-o"])
        .arg(&archive))?;
    run(Command::new("tar")
        .arg("-xzf")
        .arg(&archive)
        .arg("-C")
        .arg(into))?;
    Ok(into.join("package"))
}

/// Download Web Awesome's package into `work_dir`, and replace `vendor_dir` with the
/// `required` files of its browser build, and what they import.
fn vendor(work_dir: &Path, vendor_dir: &Path, required: &[PathBuf]) -> Result<(), Box<dyn Error>> {
    let package = unpack(
        &format!(
            "https://registry.npmjs.org/@awesome.me/webawesome/-/\
             webawesome-{WEBAWESOME_VERSION}.tgz"
        ),
        &work_dir.join("webawesome"),
    )?;
    let build = package.join("dist-cdn");

    let files = imported_closure(&build, required)?;
    if vendor_dir.exists() {
        fs::remove_dir_all(vendor_dir)?;
    }
    let mut bytes = 0;
    for file in &files {
        let to = vendor_dir.join(file);
        fs::create_dir_all(to.parent().expect("a file is in a directory"))?;
        bytes += fs::copy(build.join(file), to)?;
    }
    fs::copy(package.join("LICENSE.md"), vendor_dir.join("LICENSE.md"))?;
    println!(
        "Vendored {} files of Web Awesome {WEBAWESOME_VERSION} ({} KB) into {}",
        files.len(),
        bytes / 1024,
        vendor_dir.display()
    );
    Ok(())
}

/// Run `command`, failing if it fails.
fn run(command: &mut Command) -> Result<(), Box<dyn Error>> {
    let status = command.status()?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{command:?} failed: {status}").into())
    }
}

/// The `required` files of the browser build in `build`, and every file they import,
/// directly or not: their paths in it.
fn imported_closure(
    build: &Path,
    required: &[PathBuf],
) -> Result<BTreeSet<PathBuf>, Box<dyn Error>> {
    let mut files = BTreeSet::new();
    let mut pending: Vec<PathBuf> = required.to_vec();
    while let Some(file) = pending.pop() {
        if !build.join(&file).is_file() {
            return Err(format!("Web Awesome has no {}", file.display()).into());
        }
        if !files.insert(file.clone()) {
            continue;
        }
        let source = fs::read_to_string(build.join(&file))?;
        let imports = if file.extension().is_some_and(|ext| ext == "css") {
            stylesheet_imports(&source)
        } else {
            module_imports(&source)
        };
        let dir = file.parent().unwrap_or(Path::new(""));
        for import in imports {
            let imported = normalize(&dir.join(import))
                .ok_or_else(|| format!("{} imports {import}, outside the build", file.display()))?;
            pending.push(imported);
        }
    }
    Ok(files)
}

/// The relative paths that an ES module imports: every quoted string that starts with
/// `./` or `../` and names a `.js` or `.css` file, as in `import "../chunks/x.js"` or
/// `import("./y.js")`.  Other strings that end in `.js` are package names or URLs.
fn module_imports(source: &str) -> Vec<&str> {
    quoted_strings(source)
        .filter(|literal| literal.starts_with("./") || literal.starts_with("../"))
        .filter(|literal| literal.ends_with(".js") || literal.ends_with(".css"))
        .collect()
}

/// The relative paths that a stylesheet imports, as in `@import url('../layers.css')`
/// or `@import url('base.css')`: the URL of each `@import` that has no scheme and
/// isn't absolute.
fn stylesheet_imports(source: &str) -> Vec<&str> {
    source
        .split("@import")
        .skip(1)
        .filter_map(|rule| quoted_strings(rule).next())
        .filter(|url| !url.contains(':') && !url.starts_with('/'))
        .collect()
}

/// The contents of the strings quoted with `"` or `'` in `source`, in order.
fn quoted_strings(source: &str) -> impl Iterator<Item = &str> {
    let mut rest = source;
    std::iter::from_fn(move || {
        let start = rest.find(['"', '\''])?;
        let quote = &rest[start..start + 1];
        let after = &rest[start + 1..];
        let end = after.find(quote)?;
        rest = &after[end + 1..];
        Some(&after[..end])
    })
}

/// `path` without its `.` and `..` components, or `None` if it leaves its root.
fn normalize(path: &Path) -> Option<PathBuf> {
    let mut normal = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if !normal.pop() {
                    return None;
                }
            }
            Component::Normal(part) => normal.push(part),
            Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    Some(normal)
}
