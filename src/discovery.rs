use crate::model::{AppConfig, AppEntry};

#[cfg(not(target_arch = "wasm32"))]
pub fn discover_apps(config: &AppConfig) -> Vec<AppEntry> {
    use serde::Deserialize;
    use std::{collections::HashSet, path::PathBuf, process::Command};

    #[derive(Deserialize)]
    #[serde(rename_all = "PascalCase")]
    struct ShortcutRecord {
        name: String,
        target: String,
        arguments: Option<String>,
    }

    // Resolve all Start Menu shortcuts in one PowerShell process.
    let script = r#"
$ErrorActionPreference = 'SilentlyContinue'
$folders = @(
    (Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs'),
    (Join-Path $env:ProgramData 'Microsoft\Windows\Start Menu\Programs')
)
$shell = New-Object -ComObject WScript.Shell
$items = foreach ($folder in $folders) {
    if (Test-Path -LiteralPath $folder) {
        Get-ChildItem -LiteralPath $folder -Filter '*.lnk' -File -Recurse |
            ForEach-Object {
                $shortcut = $shell.CreateShortcut($_.FullName)
                if ($shortcut.TargetPath -and (Test-Path -LiteralPath $shortcut.TargetPath)) {
                    [PSCustomObject]@{
                        Name = $_.BaseName
                        Target = $shortcut.TargetPath
                        Arguments = $shortcut.Arguments
                    }
                }
            }
    }
}
$items | ConvertTo-Json -Compress
"#;

    let mut apps = Vec::new();
    if let Ok(output) = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", script])
        .output()
    {
        if output.status.success() {
            let text = String::from_utf8_lossy(&output.stdout);
            let records: Vec<ShortcutRecord> = serde_json::from_str(text.trim())
                .or_else(|_| serde_json::from_str::<ShortcutRecord>(text.trim()).map(|one| vec![one]))
                .unwrap_or_default();

            for record in records {
                let target = PathBuf::from(record.target);
                if target.exists() {
                    let args = record.arguments.unwrap_or_default();
                    apps.push(AppEntry {
                        name: record.name,
                        target,
                        arguments: if args.trim().is_empty() { Vec::new() } else { vec![args] },
                        source: "Start Menu".into(),
                        favorite: false,
                    });
                }
            }
        }
    }

    let mut seen: HashSet<String> = apps
        .iter()
        .map(|app| app.target.to_string_lossy().to_lowercase())
        .collect();

    for custom in &config.custom_apps {
        let key = custom.target.to_string_lossy().to_lowercase();
        if custom.target.exists() && seen.insert(key) {
            apps.push(AppEntry {
                name: custom.name.clone(),
                target: custom.target.clone(),
                arguments: custom.arguments.clone(),
                source: "Custom".into(),
                favorite: false,
            });
        }
    }

    apps.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    apps
}

#[cfg(target_arch = "wasm32")]
pub fn discover_apps(_config: &AppConfig) -> Vec<AppEntry> {
    // Browsers cannot enumerate or launch arbitrary locally installed programs.
    // These web shortcuts demonstrate the browser build and can open websites.
    [
        ("Rust", "https://www.rust-lang.org/"),
        ("GitHub", "https://github.com/"),
        ("egui", "https://www.egui.rs/"),
        ("MDN Web Docs", "https://developer.mozilla.org/"),
        ("Wikipedia", "https://www.wikipedia.org/"),
    ]
    .into_iter()
    .map(|(name, url)| AppEntry {
        name: name.into(),
        target: url.into(),
        arguments: Vec::new(),
        source: "Web shortcut".into(),
        favorite: false,
    })
    .collect()
}
