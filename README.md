<p align="center">
  <img src="isik-plasma.svg" width="80" alt="Isik icon">
</p>
<h1 align="center">Isik Plasma</h1>
<p align="center">A focused brightness controller for KDE Plasma, built with Rust and egui.</p>
<p align="center">
  <a href="https://github.com/existye4t/isik-plasma/actions/workflows/ci.yml"><img src="https://github.com/existye4t/isik-plasma/actions/workflows/ci.yml/badge.svg" alt="Rust CI"></a>
  <img src="https://img.shields.io/badge/license-MIT-blue" alt="MIT license">
  <img src="https://img.shields.io/badge/platform-Linux-orange" alt="Linux">
</p>

![Isik Plasma running on KDE Plasma](docs/window.png)

## Features

- Adjust brightness with a live slider for each KDE display.
- Save four personal presets locally.
- Refresh display state and pick up changes made in KDE.
- Use the terminal for quick status checks and adjustments.
- Install a desktop menu entry and icon for your user account.

Isik communicates with the KDE PowerDevil ScreenBrightness D-Bus interface. KDE determines whether brightness is controlled through hardware or software and stores the display configuration. Monitor support varies. Isik does not change DDC/CI settings or guarantee physical backlight control.

## Requirements

- Linux with KDE Plasma and PowerDevil
- Rust stable and Cargo
- Linux graphics and windowing development libraries required by eframe

## Install

Clone the repository and run the installer.

```bash
git clone https://github.com/existye4t/isik-plasma.git
cd isik-plasma
./install.sh
```

The installer places the binary in `~/.local/bin` and the desktop entry and icon in `~/.local/share`. Search for **Isik Plasma** in your application launcher. Ensure `~/.local/bin` is on your PATH.

## Usage

```bash
isik-plasma                      # Open the interface
isik-plasma --status             # List display brightness
isik-plasma --set display0 45     # Set one display to 45%
```

Find your display name with `--status`. Presets are stored in the user's configuration directory under `isik-plasma/preferences.json`.

## Linux packages

The [release page](https://github.com/existye4t/isik-plasma/releases) provides an x86_64 AppImage, a Flatpak bundle and a Debian package for each tagged release.

```bash
chmod +x Isik-Plasma-x86_64.AppImage
./Isik-Plasma-x86_64.AppImage
flatpak install --user ./Isik-Plasma-x86_64.flatpak
sudo apt install ./isik-plasma_0.3.0_amd64.deb
```

The Flatpak requires access to the host KDE PowerDevil D-Bus service. It is distributed as a bundle from GitHub. Flathub publication is not yet available.

### APT repository

The signed repository serves amd64 packages for systems with glibc 2.39 or newer. Download the key and check its fingerprint before adding the repository.

```bash
curl -fsSL https://existye4t.github.io/isik-plasma/isik-plasma-archive-keyring.gpg -o /tmp/isik-plasma-keyring.gpg
gpg --show-keys --with-fingerprint /tmp/isik-plasma-keyring.gpg
```

Expected fingerprint `1EE7 6DFF 05CD FA21 847A 6A04 8595 94AF 8BFA 72F9`.

```bash
sudo install -Dm644 /tmp/isik-plasma-keyring.gpg /usr/share/keyrings/isik-plasma.gpg
echo 'deb [signed-by=/usr/share/keyrings/isik-plasma.gpg] https://existye4t.github.io/isik-plasma stable main' | sudo tee /etc/apt/sources.list.d/isik-plasma.list
sudo apt update
sudo apt install isik-plasma
```

### Arch Linux

The [PKGBUILD and .SRCINFO](packaging/aur) are ready for AUR submission. The package is not yet published to AUR. To build it from this repository, run

```bash
git clone https://github.com/existye4t/isik-plasma.git
cd isik-plasma
yay -Bi ./packaging/aur
```

This builds the local PKGBUILD. The package will appear in `yay -Ss isik` once it is published to AUR. AUR publication requires an account with an authorized SSH key. See [AUR submission guidelines](https://wiki.archlinux.org/title/AUR_submission_guidelines).

## Development

```bash
cargo build --locked
cargo run --locked
cargo fmt --check
cargo clippy --locked --all-targets
```

The display backend lives in `src/backend.rs`. The interface and preferences live in `src/main.rs`. The backend requires a running Plasma session for display operations.

## License

MIT. See [LICENSE](LICENSE).
