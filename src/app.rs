use crate::{
    discovery,
    model::{favorite_key, AppConfig, AppEntry, CustomApp},
    storage,
};
use eframe::egui;
use std::{
    sync::mpsc::{self, Receiver},
    thread,
};

#[derive(PartialEq, Clone, Copy)]
enum Page { Home, AllApps, Favorites, Settings }

pub struct LaunchpadApp {
    apps: Vec<AppEntry>,
    config: AppConfig,
    query: String,
    selected: usize,
    page: Page,
    scanning: bool,
    status: String,
    scan_receiver: Option<Receiver<Vec<AppEntry>>>,
    new_name: String,
    new_path: String,
}

impl LaunchpadApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        configure_style(&cc.egui_ctx);
        let config = storage::load_config();
        let mut app = Self {
            apps: Vec::new(), config, query: String::new(), selected: 0,
            page: Page::Home, scanning: false, status: "Getting things ready…".into(),
            scan_receiver: None, new_name: String::new(), new_path: String::new(),
        };
        app.start_scan();
        app
    }

    fn start_scan(&mut self) {
        if self.scanning { return; }
        let config = self.config.clone();
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || { let _ = tx.send(discovery::discover_apps(&config)); });
        self.scan_receiver = Some(rx);
        self.scanning = true;
        self.status = "Looking through your Start Menu…".into();
    }

    fn poll_scan(&mut self) {
        let result = self.scan_receiver.as_ref().and_then(|rx| rx.try_recv().ok());
        if let Some(apps) = result {
            self.apps = apps;
            self.apply_favorites();
            self.scanning = false;
            self.scan_receiver = None;
            self.status = format!("{} apps ready", self.apps.len());
            self.selected = 0;
        }
    }

    fn apply_favorites(&mut self) {
        let favorites: std::collections::HashSet<String> = self.config.favorites.iter().cloned().collect();
        for app in &mut self.apps { app.favorite = favorites.contains(&favorite_key(app)); }
    }

    fn filtered_indices(&self) -> Vec<usize> {
        self.apps.iter().enumerate().filter_map(|(i, app)| {
            let page_match = self.page != Page::Favorites || app.favorite;
            let query_match = self.query.trim().is_empty() || app.search_text().contains(&self.query.to_lowercase());
            (page_match && query_match).then_some(i)
        }).collect()
    }

    fn launch(&mut self, index: usize) {
        let Some(app) = self.apps.get(index) else { return };
        let name = app.name.clone();
        let result = std::process::Command::new(&app.target).args(&app.arguments).spawn();
        self.status = match result {
            Ok(_) => format!("Opening {name}"),
            Err(error) => format!("Couldn't open {name}: {error}"),
        };
    }

    fn toggle_favorite(&mut self, index: usize) {
        let Some(app) = self.apps.get_mut(index) else { return };
        app.favorite = !app.favorite;
        let key = favorite_key(app);
        if app.favorite {
            if !self.config.favorites.contains(&key) { self.config.favorites.push(key); }
        } else {
            self.config.favorites.retain(|item| item != &key);
        }
        if let Err(error) = storage::save_config(&self.config) {
            self.status = format!("Couldn't save settings: {error}");
        }
    }

    fn add_custom_app(&mut self) {
        let name = self.new_name.trim().to_string();
        let path = self.new_path.trim().trim_matches('"').to_string();
        if name.is_empty() || path.is_empty() {
            self.status = "Enter an app name and its .exe path.".into();
            return;
        }
        let target = std::path::PathBuf::from(path);
        if !target.exists() {
            self.status = "That executable couldn't be found.".into();
            return;
        }
        self.config.custom_apps.push(CustomApp { name, target, arguments: Vec::new() });
        match storage::save_config(&self.config) {
            Ok(()) => {
                self.new_name.clear();
                self.new_path.clear();
                self.start_scan();
                self.status = "App added to your library.".into();
            }
            Err(error) => self.status = format!("Couldn't save settings: {error}"),
        }
    }

    fn nav_button(&mut self, ui: &mut egui::Ui, page: Page, icon: &str, label: &str) {
        let selected = self.page == page;
        let response = ui.add_sized(
            [ui.available_width(), 42.0],
            egui::Button::new(format!("{icon}   {label}")).selected(selected),
        );
        if response.clicked() { self.page = page; self.selected = 0; }
    }

    fn app_tile(&mut self, ui: &mut egui::Ui, index: usize, width: f32) {
        let Some(app) = self.apps.get(index) else { return };
        let name = app.name.clone();
        let favorite = app.favorite;
        let letter = name.chars().next().unwrap_or('?').to_uppercase().to_string();
        let response = egui::Frame::group(ui.style())
            .fill(ui.visuals().faint_bg_color)
            .show(ui, |ui| {
                ui.set_width(width);
                ui.vertical_centered(|ui| {
                    ui.add_space(5.0);
                    let icon = egui::Button::new(egui::RichText::new(letter).size(25.0).strong())
                        .min_size(egui::vec2(54.0, 54.0));
                    if ui.add(icon).clicked() { self.launch(index); }
                    ui.add_space(7.0);
                    ui.label(egui::RichText::new(name).strong().size(13.0));
                    ui.horizontal(|ui| {
                        if ui.small_button(if favorite { "★" } else { "☆" }).clicked() {
                            self.toggle_favorite(index);
                        }
                        if ui.small_button("Open").clicked() { self.launch(index); }
                    });
                });
            });
        let _ = response;
    }
}

impl eframe::App for LaunchpadApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_scan();

        let keyboard_indices = self.filtered_indices();
        for event in ctx.input(|input| input.events.clone()) {
            if let egui::Event::Key { key, pressed: true, repeat: false, .. } = event {
                match key {
                    egui::Key::ArrowDown if !keyboard_indices.is_empty() => {
                        self.selected = (self.selected + 1).min(keyboard_indices.len() - 1);
                    }
                    egui::Key::ArrowUp if !keyboard_indices.is_empty() => {
                        self.selected = self.selected.saturating_sub(1);
                    }
                    egui::Key::Enter if self.page != Page::Settings => {
                        if let Some(index) = keyboard_indices.get(self.selected) { self.launch(*index); }
                    }
                    egui::Key::Escape => {
                        self.query.clear();
                        self.page = Page::Home;
                    }
                    _ => {}
                }
            }
        }

        egui::SidePanel::left("start_sidebar")
            .resizable(false)
            .exact_width(218.0)
            .frame(egui::Frame::side_top_panel(&ctx.style()).fill(egui::Color32::from_rgb(25, 31, 43)))
            .show(ctx, |ui| {
                ui.add_space(18.0);
                ui.horizontal(|ui| {
                    ui.add_space(14.0);
                    ui.label(egui::RichText::new("▦").size(30.0).color(egui::Color32::from_rgb(105, 170, 255)));
                    ui.vertical(|ui| {
                        ui.label(egui::RichText::new("Launchpad").size(20.0).strong());
                        ui.label(egui::RichText::new("YOUR APP LIBRARY").size(9.0).weak());
                    });
                });
                ui.add_space(25.0);
                ui.label(egui::RichText::new("  HOME").size(10.0).weak());
                ui.add_space(7.0);
                self.nav_button(ui, Page::Home, "⌂", "Home");
                self.nav_button(ui, Page::AllApps, "▦", "All apps");
                self.nav_button(ui, Page::Favorites, "★", "Pinned");
                ui.add_space(20.0);
                ui.separator();
                ui.add_space(12.0);
                self.nav_button(ui, Page::Settings, "⚙", "Settings");
                ui.add_space(12.0);
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                    ui.add_space(12.0);
                    ui.label(egui::RichText::new(if self.scanning { "  Scanning apps…".to_owned() } else { format!("  {} apps found", self.apps.len()) }).small().weak());
                });
            });

        egui::TopBottomPanel::top("topbar")
            .frame(egui::Frame::top_bottom_panel(&ctx.style()).inner_margin(egui::Margin::symmetric(26, 18)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.heading(match self.page {
                        Page::Home => "Home",
                        Page::AllApps => "All apps",
                        Page::Favorites => "Pinned",
                        Page::Settings => "Settings",
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("↻  Refresh").clicked() { self.start_scan(); }
                    });
                });
                if self.page != Page::Settings {
                    ui.add_space(12.0);
                    ui.add_sized(
                        [ui.available_width(), 42.0],
                        egui::TextEdit::singleline(&mut self.query)
                            .hint_text("  Search for apps, settings, and documents")
                            .margin(egui::Margin::symmetric(12, 10)),
                    );
                }
            });

        egui::CentralPanel::default()
            .frame(egui::Frame::central_panel(&ctx.style()).inner_margin(egui::Margin::symmetric(26, 22)))
            .show(ctx, |ui| {
                if self.page == Page::Settings {
                    self.settings_ui(ui);
                    return;
                }
                let indices = self.filtered_indices();
                if self.page == Page::Home {
                    ui.label(egui::RichText::new("PINNED").size(11.0).strong().weak());
                    ui.add_space(12.0);
                    let pinned: Vec<usize> = indices.iter().copied().filter(|i| self.apps[*i].favorite).take(12).collect();
                    if pinned.is_empty() {
                        ui.label(egui::RichText::new("Your pinned apps will show up here. Use the ☆ button on any app to pin it.").weak());
                    } else {
                        let width = ((ui.available_width() - 32.0) / 3.0).max(120.0);
                        egui::Grid::new("pinned_grid").num_columns(3).spacing([12.0, 12.0]).show(ui, |ui| {
                            for (n, index) in pinned.iter().enumerate() {
                                self.app_tile(ui, *index, width);
                                if n % 3 == 2 { ui.end_row(); }
                            }
                        });
                    }
                    ui.add_space(26.0);
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("RECOMMENDED").size(11.0).strong().weak());
                        ui.label(egui::RichText::new("Your installed applications").small().weak());
                    });
                    ui.add_space(8.0);
                } else {
                    ui.label(egui::RichText::new(format!("{} apps", indices.len())).weak());
                    ui.add_space(10.0);
                }

                if indices.is_empty() {
                    ui.vertical_centered(|ui| {
                        ui.add_space(70.0);
                        ui.heading(if self.scanning { "Finding your apps…" } else { "No apps found" });
                        ui.label(if self.query.is_empty() { "Try refreshing or add an app in Settings." } else { "Try a different search." });
                    });
                } else {
                    egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
                        let mut previous_letter = String::new();
                        for index in indices {
                            if self.page == Page::Home && self.apps[index].favorite { continue; }
                            let name = self.apps[index].name.clone();
                            let letter = name.chars().next().unwrap_or('#').to_uppercase().to_string();
                            if self.page != Page::Home && letter != previous_letter {
                                ui.add_space(9.0);
                                ui.label(egui::RichText::new(&letter).size(12.0).strong().color(egui::Color32::from_rgb(110, 170, 255)));
                                previous_letter = letter;
                            }
                            let target = self.apps[index].target.display().to_string();
                            let favorite = self.apps[index].favorite;
                            egui::Frame::group(ui.style()).fill(ui.visuals().faint_bg_color).show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.add_sized([34.0, 34.0], egui::Button::new(egui::RichText::new(letter).strong().size(17.0)));
                                    ui.vertical(|ui| {
                                        ui.label(egui::RichText::new(name).strong());
                                        ui.label(egui::RichText::new(target).small().weak());
                                    });
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if ui.button("Open").clicked() { self.launch(index); }
                                        if ui.button(if favorite { "★" } else { "☆" }).clicked() { self.toggle_favorite(index); }
                                    });
                                });
                            });
                            ui.add_space(4.0);
                        }
                    });
                }
            });

        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(&self.status).small().weak());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new("Enter to open  •  Search to find anything").small().weak());
                });
            });
        });

        if self.scanning { ctx.request_repaint_after(std::time::Duration::from_millis(100)); }
    }
}

impl LaunchpadApp {
    fn settings_ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Personalize Launchpad");
        ui.label("Add programs that aren't detected in your Windows Start Menu.");
        ui.add_space(20.0);
        ui.label("Application name");
        ui.add_sized([ui.available_width().min(520.0), 38.0], egui::TextEdit::singleline(&mut self.new_name).hint_text("e.g. My Game"));
        ui.add_space(10.0);
        ui.label("Executable (.exe) path");
        ui.add_sized([ui.available_width().min(520.0), 38.0], egui::TextEdit::singleline(&mut self.new_path).hint_text(r"C:\Program Files\Example\app.exe"));
        ui.add_space(14.0);
        if ui.button("＋  Add to app library").clicked() { self.add_custom_app(); }
        ui.add_space(28.0);
        ui.separator();
        ui.add_space(12.0);
        ui.label(egui::RichText::new("ABOUT").size(10.0).weak());
        ui.label("Launchpad scans the current-user and all-users Windows Start Menu folders. Your pinned apps and custom entries are saved in your local AppData folder.");
    }
}

fn configure_style(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(10.0, 8.0);
    style.visuals = egui::Visuals::dark();
    ctx.set_style(style);
}
