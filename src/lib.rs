//! eos-ui — the shared Slint-on-Orbital backend for E-OS GUI applications.
//!
//! Public items must be documented (`missing_docs` warns otherwise) — this crate
//! is the reference every E-OS app depends on.
//!
//! Modern Slint has no working Redox backend (its winit backend does not compile
//! for Redox; the old slint 1.1 + winit 0.28 pair aborts on the removed legacy
//! `event:` kernel scheme). E-OS apps therefore drive Slint's software renderer
//! directly over orbclient. This crate packages that backend plus the font
//! bootstrap so each app is one `eos_ui::init("Title")` call away from a window.
//!
//! ```no_run
//! # slint::slint! { export component MyWindow inherits Window { } }
//! eos_ui::init("My App");
//! let win = MyWindow::new().unwrap();
//! win.run().unwrap();
//! ```
#![warn(missing_docs)]

#[cfg(target_os = "redox")]
mod orbital;
#[cfg(target_os = "redox")]
pub use orbital::OrbitalPlatform;

/// Register the image's TTF fonts with Slint's fontique collection.
///
/// Fontique has no system-font discovery on Redox, so an empty collection panics
/// the software renderer on the first text draw; the E-OS image ships DejaVu
/// under `/usr/share/fonts` (the `dejavu` package). Walks that tree, registers
/// every TTF, and wires the sans-serif / system-ui / monospace generics plus the
/// Latin fallback. A no-op-ish call on non-Redox hosts (their Slint backend has
/// its own font stack), but safe to call anywhere.
pub fn register_system_fonts() {
    use slint::fontique_010::fontique;

    fn collect_ttfs(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        if let Ok(entries) = std::fs::read_dir(dir) {
            let mut entries: Vec<_> = entries.flatten().map(|e| e.path()).collect();
            entries.sort();
            for path in entries {
                if path.is_dir() {
                    collect_ttfs(&path, out);
                } else if path
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("ttf"))
                {
                    out.push(path);
                }
            }
        }
    }

    let mut paths = Vec::new();
    collect_ttfs(std::path::Path::new("/usr/share/fonts"), &mut paths);
    if paths.is_empty() {
        return;
    }

    let mut collection = slint::fontique_010::shared_collection();
    let mut sans = Vec::new();
    let mut mono = Vec::new();
    for path in &paths {
        let Ok(bytes) = std::fs::read(path) else {
            continue;
        };
        let blob = fontique::Blob::new(std::sync::Arc::new(bytes));
        let fonts = collection.register_fonts(blob, None);
        let is_mono = path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.contains("Mono"));
        for (family, _) in &fonts {
            if is_mono {
                mono.push(*family);
            } else {
                sans.push(*family);
            }
        }
    }
    if sans.is_empty() {
        sans = mono.clone();
    }
    if mono.is_empty() {
        mono = sans.clone();
    }
    collection.set_generic_families(fontique::GenericFamily::SansSerif, sans.iter().copied());
    collection.set_generic_families(fontique::GenericFamily::SystemUi, sans.iter().copied());
    collection.set_generic_families(fontique::GenericFamily::Monospace, mono.iter().copied());
    collection.append_fallbacks(
        fontique::FallbackKey::new(fontique::Script::from_str_unchecked("Latn"), None),
        sans.iter().copied(),
    );
}

/// Install the E-OS Slint platform and register the image's fonts.
///
/// Call this once before creating any Slint window. `window_title` is the
/// orbital window title. On non-Redox hosts this is a no-op — the app runs on
/// Slint's own backend (useful for host-side development builds).
pub fn init(window_title: &str) {
    #[cfg(target_os = "redox")]
    {
        slint::platform::set_platform(Box::new(OrbitalPlatform::new(window_title)))
            .expect("eos-ui: cannot set the orbital platform");
        register_system_fonts();
    }
    #[cfg(not(target_os = "redox"))]
    let _ = window_title;
}
