# eos-ui

The shared **Slint-on-Orbital** backend for [E-OS](https://gitlab.com/e-os/e-os)
GUI applications.

Modern Slint has no working Redox backend — its winit backend does not compile
for Redox, and the old slint 1.1 + winit 0.28 pair aborts at runtime on the
`event:` kernel scheme the current kernel removed. `eos-ui` instead drives
Slint's pure software renderer directly over `orbclient` (the library the whole
Crimson desktop is built on): it maps orbital pointer/keyboard/scroll/resize
events to Slint, renders into the orbital window, and registers the image's
DejaVu fonts with fontique (which has no Redox font discovery of its own).

## Usage

```rust
slint::include_modules!();

fn main() {
    eos_ui::init("My App");          // install the platform + register fonts
    let win = MainWindow::new().unwrap();
    win.run().unwrap();
}
```

`init` is a no-op on non-Redox hosts (the app falls back to Slint's own
backend), so a crate can keep a host-side development build.

Pin `slint` to the same `1.17` line as `eos-ui` and enable the
`renderer-software` feature. First used by
[`eos-notes`](https://gitlab.com/e-os/eos-notes).

## Hosting

Dev + CI on GitLab (`gitlab.com/e-os/eos-ui`); `github.com/Gh0s777tt/eos-ui` is
a read-only mirror the build recipes fetch from. License: AGPL-3.0-or-later.
