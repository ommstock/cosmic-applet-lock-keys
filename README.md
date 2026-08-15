# COSMIC Applet Lock Keys

Lock Keys (Num Lock, Caps Lock, Scroll Lock) indicator applet for the [COSMIC™ desktop environment](https://github.com/pop-os/cosmic-epoch) built with Rust and [`libcosmic`](https://github.com/pop-os/libcosmic).

Designed especially for laptops and keyboards without physical LED indicators (like HP Victus, compact mechanical keyboards, etc.).

---

## Features

- 🔢 **Real-time Num Lock & Caps Lock status:** High-performance hardware monitoring via Linux sysfs (`/sys/class/leds/`).
- 🎨 **Native COSMIC Design:** Integrates seamlessly with COSMIC Desktop's light/dark themes and styling.
- 🎛️ **Customizable Panel Indicators:** Toggle visibility for `1` (Num Lock), `A` (Caps Lock), and `S` (Scroll Lock) individually in the applet settings.
- 🌐 **Multilingual (i18n):** Fluent localizations included for English and Spanish.

---

## Building and Running

### Prerequisites

Make sure you have Rust and development dependencies installed:

```bash
sudo apt install -y cargo rustc pkg-config libxkbcommon-dev libfontconfig1-dev
```

### Build

```bash
# Debug build
cargo build

# Release build
cargo build --release
```

### Run / Test

You can test the applet directly:

```bash
cargo run --release
```

---

## Installation

### User Installation (no root required)

```bash
# Copy binary
mkdir -p ~/.local/bin ~/.local/share/applications ~/.local/share/icons/hicolor/scalable/apps
cp target/release/cosmic-applet-lock-keys ~/.local/bin/

# Copy desktop and icon files
cp target/xdgen/app.desktop ~/.local/share/applications/com.system76.CosmicAppletLockKeys.desktop
cp resources/icon.svg ~/.local/share/icons/hicolor/scalable/apps/com.system76.CosmicAppletLockKeys.svg
```

### System Installation (via Just)

If you have `just` installed:

```bash
sudo just install
```

Once installed, open **COSMIC Settings $\rightarrow$ Desktop $\rightarrow$ Panel $\rightarrow$ Applets** and add **Lock Keys Applet** to your panel!

---

## License

GPL-3.0-or-later
