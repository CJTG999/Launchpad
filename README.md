# Launchpad

A lightweight application launcher built with **Rust + egui**.

## Builds

| Target | Output | Purpose |
|---|---|---|
| Windows x64 | `launchpad.exe` | Native desktop launcher |
| WebAssembly | GitHub Pages site | Browser demonstration / web shortcuts |

## Windows features

- Discover shortcuts in the current-user and all-users Start Menu.
- Search installed applications.
- Launch applications with a button or Enter.
- Navigate results with the arrow keys.
- Save favorites.
- Add custom executable paths.
- Store settings under `%LOCALAPPDATA%\Launchpad\config.json`.

## Browser edition limitations

The WebAssembly build shares the interface and favorites system, but browsers cannot enumerate installed Windows applications or execute local programs. The browser edition therefore displays sample web shortcuts that open in a new tab. Browser favorites are saved in local storage.

## Run locally on Windows

Install the stable Rust toolchain from https://rustup.rs/, then:

```powershell
cargo run --release
```

Build the Windows executable:

```powershell
cargo build --release
```

## Build the WebAssembly version locally

Install the wasm target and Trunk:

```powershell
rustup target add wasm32-unknown-unknown
cargo install trunk
trunk serve
```

## GitHub Actions

The workflow in `.github/workflows/build.yml`:

- Builds a Windows x64 release artifact on pushes and pull requests.
- Builds the WebAssembly site.
- Deploys the browser build to GitHub Pages when changes reach `main`.
- Attaches the Windows ZIP to GitHub Releases when you push a tag such as `v0.1.0`.

### Enable GitHub Pages

In the repository, open **Settings → Pages** and set **Build and deployment → Source** to **GitHub Actions**.

After the workflow deploys, the site will be available at:

https://cjtg999.github.io/Launchpad/

## Release a Windows build

Create and push a version tag:

```bash
git tag v0.1.0
git push origin v0.1.0
```

The Windows ZIP will be attached to the resulting GitHub Release.
