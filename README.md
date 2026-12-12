# Launchpad

A lightweight **Windows application launcher** built with Rust + egui, styled around the Windows Start menu.

## What it does

- Finds shortcuts in both your user Start Menu and the all-users Start Menu.
- Search installed applications by name and path.
- Pin favorite apps to the Home screen.
- Launch apps with the mouse.
- Add custom executable paths for apps that aren't detected automatically.
- Save favorites and custom entries in `%LOCALAPPDATA%\Launchpad\config.json`.

## Installer

Download **Launchpad-Setup.exe** from the [Releases page](https://github.com/CJTG999/Launchpad/releases).

The installer:
- Installs Launchpad under **Program Files**.
- Adds Launchpad to the Windows Start Menu so you can search for it.
- Offers an optional desktop shortcut.
- Includes the app itself; it does not download the program during installation.
- Uses the same installer identity and install folder for updates. Running a newer installer replaces the installed app files while leaving your settings in Local AppData intact.
- Includes an uninstaller in Windows Installed apps.

## Build locally

Install the stable Rust toolchain from https://rustup.rs/ and Inno Setup 6.

```powershell
cargo build --release --target x86_64-pc-windows-msvc
iscc installer/launchpad.iss
```

The installer will be created at `dist\Launchpad-Setup.exe`.

## GitHub Actions

Every push to `main` builds a Windows installer and publishes it as a GitHub prerelease. Pull requests build the installer for validation but do not publish it. Pushing a version tag such as `v0.2.0` attaches the installer to a normal GitHub Release.

There is no WebAssembly build or GitHub Pages deployment. Launchpad is a native Windows app.
