use crate::{
    discovery,
    model::{favorite_key, AppConfig, AppEntry, CustomApp},
    storage,
};
use eframe::egui;

#[cfg(not(target_arch = "wasm32"))]
use std::{
    sync::mpsc::{self, Receiver},
    thread,
};

#[derive(PartialEq, Clone, Copy)]
enum Page {
    Apps,
    Favorites,
    Settings,
}

pub struct LaunchpadApp {
    apps: Vec<AppEntry>,
    config: AppConfig,
    query: String,
    selected: usize,
    page: Page,
    scanning: bool,
    status: String,
    #[cfg(not(target_arch = "wasm32"))]
    scan_receiver: Option<Receiver<Vec<AppEntry>>>,
    new_name: String,
    new_path: String,
}

impl LaunchpadApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        configure_style(&cc.egui_ctx);
        let config = storage::load_config();
        let mut app = Self {
            apps: Vec::new(),
            config,
            query: String::new(),
            selected: 0,
            page: Page::Apps,
            scanning: false,
            status: "Loading applications…".into(),
            #[cfg(not(target_arch = "wasm32"))]
            scan_receiver: None,
            new_name: String::new(),
            new_path: String::new(),
        };
        app.start_scan();
        app
    }

    fn start_scan(&mut self) {
        if self.scanning {
            return;
        }

        #[cfg(not(target_arch = "wasm32"))]
        {
            let config = self.config.clone();
            let (tx, rx) = mpsc::channel();
            thread::spawn(move || {
                let _ = tx.send(discovery::discover_apps(&config));
            });
            self.scan_receiver = Some(rx);
            self.scanning = true;
            self.status = "Scanning Windows Start Menu…".into();
        }

        #[cfg(target_arch = "wasm32")]
        {
            self.apps = discovery::discover_apps(&self.config);
            self.apply_favorites();
            self.scanning = false;
            self.status = format!("{} web shortcuts loaded", self.apps.len());
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn poll_scan(&mut self) {
        let result = self.scan_receiver.as_ref().and_then(|rx| rx.try_recv().ok());
        if let Some(apps) = result {
            self.apps = apps;
            self.apply_favorites();
            self.scanning = false;
            self.scan_receiver = None;
            self.status = format!("{} applications found", self.apps.len());
            self.selected = 0;
        }
    }

    fn apply_favorites(&mut self) {
        let favorites: std::collections::HashSet<String> =
            self.config.favorites.iter().cloned().collect();
        for app in &mut self.apps {
            app.favorite = favorites.contains(&favorite_key(app));
        }
    }

    fn filtered_indices(&self) -> Vec<usize> {
        self.apps
            .iter()
            .enumerate()
            .filter_map(|(index, app)| {
                let page_match = self.page != Page::Favorites || app.favorite;
                let query_match = self.query.trim().is_empty()
                    || app.search_text().contains(&self.query.to_lowercase());
                (page_match && query_match).then_some(index)
            })
            .collect()
    }

    fn launch(&mut self, index: usize) {
        let Some(app) = self.apps.get(index) else { return };

        #[cfg(not(target_arch = "wasm32"))]
        {
            let mut command = std::process::Command::new(&app.target);
            command.args(&app.arguments);
            self.status = match command.spawn() {
                Ok(_) => format!("Launched {}", app.name),
                Err(error) => format!("Could not launch {}: {}", app.name, error),
            };
        }

        #[cfg(target_arch = "wasm32")]
        {
            let url = app.target.to_string_lossy().to_string();
            self.status = match web_sys::window().and_then(|window| window.open_with_url(&url).ok().flatten()) {
                Some(_) => format!("Opened {}", app.name),
                None => "The browser blocked the new tab. Allow pop-ups and try again.".into(),
            };
        }
    }

    fn toggle_favorite(&mut self, index: usize) {
        let Some(app) = self.apps.get_mut(index) else { return };
        app.favorite = !app.favorite;
        let key = favorite_key(app);
        if app.favorite {
            if !self.config.favorites.contains(&key) {
                self.config.favorites.push(key);
            }
        } else {
            self.config.favorites.retain(|item| item != &key);
        }
        if let Err(error) = storage::save_config(&self.config) {
            self.status = format!("Could not save settings: {error}");
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn add_custom_app(&mut self) {
        let name = self.new_name.trim().to_string();
        let path = self.new_path.trim().trim_matches('"').to_string();
        if name.is_empty() || path.is_empty() {
            self.status = "Enter both an application name and executable path.".into();
            return;
        }

        let target = std::path::PathBuf::from(path);
        if !target.exists() {
            self.status = "That file does not exist.".into();
            return;
        }

        self.config.custom_apps.push(CustomApp {
            name,
            target,
            arguments: Vec::new(),
        });

        match storage::save_config(&self.config) {
            Ok(()) => {
                self.new_name.clear();
                self.new_path.clear();
                self.start_scan();
                self.status = "Custom application added.".into();
            }
            Err(error) => self.status = format!("Could not save settings: {error}"),
        }
    }

    fn handle_keyboard(&mut self, ctx: &egui::Context, indices: &[usize]) {
        for event in ctx.input(|input| input.events.clone()) {
            if let egui::Event::Key { key, pressed: true, repeat: false, .. } = event {
                match key {
                    egui::Key::ArrowDown if !indices.is_empty() => {
                        self.selected = (self.selected + 1).min(indices.len() - 1);
                    }
                    egui::Key::ArrowUp if !indices.is_empty() => {
                        self.selected = self.selected.saturating_sub(1);
                    }
                    egui::Key::Enter if !indices.is_empty() && self.page != Page::Settings => {
                        self.launch(indices[self.selected.min(indices.len() - 1)]);
                    }
                    egui::Key::Escape => {
                        self.query.clear();
                        self.page = Page::Apps;
                    }
                    _ => {}
                }
            }
        }
    }
}

impl eframe::App for LaunchpadApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        #[cfg(not(target_arch = "wasm32"))]
        self.poll_scan();

        egui::TopBottomPanel::top("header").show(ctx, |ui| {
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.heading("Launchpad");
                ui.label(egui::RichText::new("APP LAUNCHER").small().weak());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    #[cfg(not(target_arch = "wasm32"))]
                    if ui.button("↻  Rescan").clicked() {
                        self.start_scan();
                    }
                    if ui.selectable_label(self.page == Page::Settings, "Settings").clicked() {
                        self.page = Page::Settings;
                    }
                });
            });
            ui.add_space(10.0);
            if self.page != Page::Settings {
                let response = ui.add(
                    egui::TextEdit::singleline(&mut self.query)
                        .hint_text("Search applications…")
                        .desired_width(f32::INFINITY)
                        .margin(egui::Margin::symmetric(12, 11)),
                );
                if !response.has_focus() && self.query.is_empty() {
                    response.request_focus();
                }
            }
            ui.add_space(12.0);
        });

        egui::SidePanel::left("navigation")
            .resizable(false)
            .default_width(132.0)
            .show(ctx, |ui| {
                ui.add_space(8.0);
                ui.label(egui::RichText::new("LIBRARY").small().weak());
                ui.add_space(6.0);
                if ui.selectable_label(self.page == Page::Apps, "▦  All apps").clicked() {
                    self.page = Page::Apps;
                }
                if ui.selectable_label(self.page == Page::Favorites, "★  Favorites").clicked() {
                    self.page = Page::Favorites;
                }
                ui.add_space(18.0);
                ui.separator();
                ui.label(egui::RichText::new("STATUS").small().weak());
                ui.label(if self.scanning { "Scanning…" } else { &self.status });
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            if self.page == Page::Settings {
                self.settings_ui(ui);
                return;
            }

            let indices = self.filtered_indices();
            self.handle_keyboard(ctx, &indices);

            ui.horizontal(|ui| {
                ui.heading(if self.page == Page::Favorites { "Favorites" } else { "Applications" });
                ui.label(egui::RichText::new(indices.len().to_string()).weak());
            });
            ui.add_space(8.0);

            if indices.is_empty() {
                ui.vertical_centered(|ui| {
                    ui.add_space(65.0);
                    ui.heading(if self.scanning { "Finding applications…" } else { "No applications found" });
                    ui.label(if self.query.is_empty() {
                        "Try adding an application in Settings or rescan."
                    } else {
                        "Try a different search."
                    });
                });
            } else {
                egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
                    for (visible_index, app_index) in indices.iter().enumerate() {
                        let app = &self.apps[*app_index];
                        let name = app.name.clone();
                        let target = app.target.display().to_string();
                        let favorite = app.favorite;
                        let selected = visible_index == self.selected;

                        let response = egui::Frame::group(ui.style())
                            .fill(if selected { ui.visuals().selection.bg_fill } else { ui.visuals().faint_bg_color })
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.vertical(|ui| {
                                        ui.label(egui::RichText::new(name).strong());
                                        ui.label(egui::RichText::new(target).small().weak());
                                    });
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if ui.button(if favorite { "★" } else { "☆" }).on_hover_text("Toggle favorite").clicked() {
                                            self.toggle_favorite(*app_index);
                                        }
                                        if ui.button("Launch").clicked() {
                                            self.launch(*app_index);
                                        }
                                    });
                                });
                            });
                        if response.response.clicked() {
                            self.selected = visible_index;
                        }
                        ui.add_space(4.0);
                    }
                });
            }
        });

        egui::TopBottomPanel::bottom("footer").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(&self.status).small().weak());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new("↑ ↓ navigate  •  Enter launch  •  Esc clear").small().weak());
                });
            });
        });

        #[cfg(not(target_arch = "wasm32"))]
        if self.scanning {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
    }
}

impl LaunchpadApp {
    fn settings_ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Settings");
        ui.add_space(8.0);

        #[cfg(not(target_arch = "wasm32"))]
        {
            ui.label("Add an application that isn't detected automatically.");
            ui.add_space(12.0);
            ui.label("Application name");
            ui.text_edit_singleline(&mut self.new_name);
            ui.add_space(8.0);
            ui.label("Executable path");
            ui.text_edit_singleline(&mut self.new_path);
            ui.add_space(10.0);
            if ui.button("Add application").clicked() {
                self.add_custom_app();
            }
            ui.add_space(20.0);
            ui.separator();
            ui.label("Launchpad discovers Windows Start Menu shortcuts.");
        }

        #[cfg(target_arch = "wasm32")]
        {
            ui.label("This is the browser edition of Launchpad.");
            ui.label("Browsers cannot inspect installed desktop applications or run local executables.");
            ui.label("Favorites are saved in this browser using local storage.");
        }
    }
}

fn configure_style(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(10.0, 8.0);
    style.visuals = egui::Visuals::dark();
    ctx.set_style(style);
}
