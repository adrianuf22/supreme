use std::path::{Path, PathBuf};
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use eframe::egui::{
    self, text::LayoutJob, Color32, FontId, Key, KeyboardShortcut, Modifiers, RichText,
};

use crate::document::Document;
use crate::highlight::{self, Source, Syntaxes};
use crate::tree::Node;

const FONT_SIZE: f32 = 14.0;
const MESSAGE_TTL: Duration = Duration::from_secs(5);
/// Highlighting time per frame; the rest continues on the next frame.
const HIGHLIGHT_BUDGET: Duration = Duration::from_millis(8);

// Palette carried over from the original druid layout.
const MENU_BG: Color32 = Color32::from_rgb(0x5b, 0x5b, 0x5b);
const SIDEBAR_BG: Color32 = Color32::from_rgb(0x44, 0x44, 0x44);
const TABS_BG: Color32 = Color32::from_rgb(0x65, 0x65, 0x7a);
const EDITOR_BG: Color32 = Color32::from_rgb(0x29, 0x2a, 0x3d);
const GUTTER_FG: Color32 = Color32::from_rgb(0x70, 0x72, 0x90);
const CARET: Color32 = Color32::from_rgb(0xff, 0xd2, 0x7a);
const SELECTION: Color32 = Color32::from_rgb(0x45, 0x47, 0x6a);

const SC_NEW: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::N);
const SC_OPEN: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::O);
const SC_SAVE: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::S);
const SC_SAVE_AS: KeyboardShortcut =
    KeyboardShortcut::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::S);
const SC_CLOSE: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::W);
const SC_NEXT: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::PageDown);
const SC_PREV: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::PageUp);
const SC_QUIT: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::Q);

enum Action {
    NewFile,
    OpenFolder,
    OpenFile(PathBuf),
    Activate(usize),
    Save,
    SaveAs,
    Close(usize),
    RefreshTree,
    RemoveFolder(usize),
    Quit,
}

enum Dialog {
    OpenFolder { input: String, error: Option<String> },
    SaveAs { doc_id: u64, input: String, error: Option<String>, close_after: bool },
    ConfirmClose { doc_id: u64 },
    ConfirmQuit { error: Option<String> },
}

pub struct Supreme {
    roots: Vec<Node>,
    incoming: Receiver<Vec<PathBuf>>,
    syntaxes: Syntaxes,
    docs: Vec<Document>,
    active: Option<usize>,
    next_id: u64,
    dialog: Option<Dialog>,
    message: Option<(String, bool, Instant)>,
    focus_editor: bool,
    allow_close: bool,
    title: String,
}

impl Supreme {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        paths: Vec<PathBuf>,
        incoming: Receiver<Vec<PathBuf>>,
    ) -> Self {
        let mut visuals = egui::Visuals::dark();
        visuals.text_cursor.stroke.color = CARET;
        visuals.selection.bg_fill = SELECTION;
        cc.egui_ctx.set_visuals(visuals);
        let mut app = Self {
            roots: Vec::new(),
            incoming,
            syntaxes: Syntaxes::load(),
            docs: Vec::new(),
            active: None,
            next_id: 1,
            dialog: None,
            message: None,
            focus_editor: false,
            allow_close: false,
            title: String::new(),
        };
        app.open_paths(&paths);
        app
    }

    /// Opens command-line or `-a` paths: folders join the sidebar, files open
    /// in tabs. A lone file with no folder open also shows its own folder.
    fn open_paths(&mut self, paths: &[PathBuf]) {
        let only_files = paths.iter().all(|p| !p.is_dir());
        for path in paths {
            if path.is_dir() {
                self.add_folder(path);
            } else if path.is_file() {
                if only_files && self.roots.is_empty() {
                    if let Some(parent) = path.parent() {
                        self.add_folder(parent);
                    }
                }
                self.open_file(path);
            } else if path.parent().is_some_and(Path::is_dir) {
                let id = self.take_id();
                self.push_doc(Document::new_at(id, path));
            } else {
                self.error(format!("{}: no such file or folder", path.display()));
            }
        }
    }

    // ---- state changes -------------------------------------------------

    fn info(&mut self, msg: impl Into<String>) {
        self.message = Some((msg.into(), false, Instant::now()));
    }

    fn error(&mut self, msg: impl Into<String>) {
        self.message = Some((msg.into(), true, Instant::now()));
    }

    fn take_id(&mut self) -> u64 {
        self.next_id += 1;
        self.next_id
    }

    fn index_of(&self, doc_id: u64) -> Option<usize> {
        self.docs.iter().position(|d| d.id == doc_id)
    }

    fn activate(&mut self, index: usize) {
        if index < self.docs.len() {
            self.active = Some(index);
            self.focus_editor = true;
        }
    }

    fn new_file(&mut self) {
        let id = self.take_id();
        self.push_doc(Document::untitled(id));
    }

    /// Adds a tab, picks its language and makes it the active one.
    fn push_doc(&mut self, mut doc: Document) {
        doc.language = self.syntaxes.detect(doc.path.as_deref(), &doc.text);
        self.docs.push(doc);
        self.activate(self.docs.len() - 1);
    }

    fn open_file(&mut self, path: &Path) {
        if let Some(i) = self.docs.iter().position(|d| d.path.as_deref() == Some(path)) {
            self.activate(i);
            return;
        }
        let id = self.take_id();
        match Document::open(id, path) {
            Ok(doc) => self.push_doc(doc),
            Err(e) => self.error(format!("Can't open {}: {e}", path.display())),
        }
    }

    fn save(&mut self, index: usize, close_after: bool) {
        let doc = &mut self.docs[index];
        if doc.path.is_none() {
            let doc_id = doc.id;
            let input = self.default_dir().join("untitled.txt").display().to_string();
            self.dialog = Some(Dialog::SaveAs { doc_id, input, error: None, close_after });
            return;
        }
        match doc.save() {
            Ok(()) => {
                let name = doc.name();
                self.info(format!("Saved {name}"));
                if close_after {
                    self.remove(index);
                }
            }
            Err(e) => {
                let msg = format!("Can't save {}: {e}", doc.name());
                self.error(msg);
            }
        }
    }

    fn save_as_dialog(&mut self, index: usize) {
        let doc = &self.docs[index];
        let input = match &doc.path {
            Some(p) => p.display().to_string(),
            None => self.default_dir().join("untitled.txt").display().to_string(),
        };
        self.dialog = Some(Dialog::SaveAs { doc_id: doc.id, input, error: None, close_after: false });
    }

    fn close(&mut self, index: usize) {
        if self.docs[index].is_dirty() {
            self.dialog = Some(Dialog::ConfirmClose { doc_id: self.docs[index].id });
        } else {
            self.remove(index);
        }
    }

    fn remove(&mut self, index: usize) {
        self.docs.remove(index);
        self.active = match self.active {
            _ if self.docs.is_empty() => None,
            Some(a) if a > index || a == self.docs.len() => Some(a - 1),
            other => other,
        };
        self.focus_editor = true;
    }

    fn add_folder(&mut self, path: &Path) {
        if !self.roots.iter().any(|r| r.path == path) {
            self.roots.push(Node::new(path));
        }
    }

    fn refresh_roots(&mut self, inside: Option<&Path>) {
        for root in &mut self.roots {
            if inside.map_or(true, |p| p.starts_with(&root.path)) {
                *root = Node::new(&root.path.clone());
            }
        }
    }

    fn default_dir(&self) -> PathBuf {
        self.roots
            .first()
            .map(|r| r.path.clone())
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_default()
    }

    fn apply(&mut self, ctx: &egui::Context, action: Action) {
        match action {
            Action::NewFile => self.new_file(),
            Action::OpenFolder => {
                let input = self.default_dir().display().to_string();
                self.dialog = Some(Dialog::OpenFolder { input, error: None });
            }
            Action::OpenFile(p) => self.open_file(&p),
            Action::Activate(i) => self.activate(i),
            Action::Save => {
                if let Some(i) = self.active {
                    self.save(i, false);
                }
            }
            Action::SaveAs => {
                if let Some(i) = self.active {
                    self.save_as_dialog(i);
                }
            }
            Action::Close(i) => self.close(i),
            Action::RefreshTree => self.refresh_roots(None),
            Action::RemoveFolder(i) => {
                self.roots.remove(i);
            }
            Action::Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
        }
    }

    // ---- frame ---------------------------------------------------------

    fn shortcuts(&self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        if self.dialog.is_some() {
            return;
        }
        ctx.input_mut(|i| {
            // Shift+Ctrl+S must be checked before Ctrl+S.
            if i.consume_shortcut(&SC_SAVE_AS) {
                actions.push(Action::SaveAs);
            }
            if i.consume_shortcut(&SC_SAVE) {
                actions.push(Action::Save);
            }
            if i.consume_shortcut(&SC_NEW) {
                actions.push(Action::NewFile);
            }
            if i.consume_shortcut(&SC_OPEN) {
                actions.push(Action::OpenFolder);
            }
            if i.consume_shortcut(&SC_QUIT) {
                actions.push(Action::Quit);
            }
            if let Some(a) = self.active {
                let n = self.docs.len();
                if i.consume_shortcut(&SC_CLOSE) {
                    actions.push(Action::Close(a));
                }
                if i.consume_shortcut(&SC_NEXT) {
                    actions.push(Action::Activate((a + 1) % n));
                }
                if i.consume_shortcut(&SC_PREV) {
                    actions.push(Action::Activate((a + n - 1) % n));
                }
            }
        });
    }

    fn menu_bar(&self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        egui::TopBottomPanel::top("menu")
            .frame(egui::Frame::default().fill(MENU_BG).inner_margin(4.0))
            .show(ctx, |ui| {
                egui::menu::bar(ui, |ui| {
                    ui.menu_button("File", |ui| {
                        let mut item = |ui: &mut egui::Ui, label: &str, sc: &KeyboardShortcut, action: Option<Action>| {
                            let button = egui::Button::new(label).shortcut_text(ui.ctx().format_shortcut(sc));
                            if ui.add_enabled(action.is_some(), button).clicked() {
                                actions.extend(action);
                                ui.close_menu();
                            }
                        };
                        let active = self.active;
                        item(ui, "New File", &SC_NEW, Some(Action::NewFile));
                        item(ui, "Add Folder…", &SC_OPEN, Some(Action::OpenFolder));
                        item(ui, "Save", &SC_SAVE, active.map(|_| Action::Save));
                        item(ui, "Save As…", &SC_SAVE_AS, active.map(|_| Action::SaveAs));
                        item(ui, "Close Tab", &SC_CLOSE, active.map(Action::Close));
                        ui.separator();
                        item(ui, "Quit", &SC_QUIT, Some(Action::Quit));
                    });
                });
            });
    }

    fn status_bar(&self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("status")
            .frame(egui::Frame::default().fill(MENU_BG).inner_margin(egui::Margin::symmetric(8, 3)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if let Some(doc) = self.active.map(|i| &self.docs[i]) {
                        let path = match &doc.path {
                            Some(p) => p.display().to_string(),
                            None => "untitled".into(),
                        };
                        let state = if doc.is_dirty() { " — modified" } else { "" };
                        ui.label(format!("{path}{state}"));
                    }
                    if let Some((msg, is_error, _)) = &self.message {
                        ui.separator();
                        let color = if *is_error { Color32::from_rgb(0xff, 0x90, 0x90) } else { Color32::LIGHT_GREEN };
                        ui.label(RichText::new(msg).color(color));
                    }
                    if let Some(doc) = self.active.map(|i| &self.docs[i]) {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let source = match doc.language.source {
                                Source::FileName => "Chosen by the file name",
                                Source::FirstLine => "Chosen by the first line",
                                Source::Nothing => "No language matched",
                            };
                            ui.label(doc.language.label()).on_hover_text(source);
                            ui.separator();
                            ui.label(format!("Line {}, Column {}", doc.line, doc.column));
                        });
                    }
                });
            });
    }

    fn sidebar(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        let active_path = self.active.and_then(|i| self.docs[i].path.clone());
        egui::SidePanel::left("folders")
            .resizable(true)
            .default_width(250.0)
            .frame(egui::Frame::default().fill(SIDEBAR_BG).inner_margin(6.0))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("FOLDERS").strong());
                    if !self.roots.is_empty() {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("⟳").on_hover_text("Refresh").clicked() {
                                actions.push(Action::RefreshTree);
                            }
                        });
                    }
                });
                ui.separator();
                if self.roots.is_empty() {
                    if ui.button("Add Folder…").clicked() {
                        actions.push(Action::OpenFolder);
                    }
                } else {
                    egui::ScrollArea::both().auto_shrink(false).show(ui, |ui| {
                        for (i, root) in self.roots.iter_mut().enumerate() {
                            let header = egui::CollapsingHeader::new(RichText::new(&root.name).strong())
                                .id_salt(&root.path)
                                .default_open(true)
                                .show(ui, |ui| {
                                    for child in root.children() {
                                        tree_node(ui, child, active_path.as_deref(), actions);
                                    }
                                });
                            header
                                .header_response
                                .on_hover_text(root.path.display().to_string())
                                .context_menu(|ui| {
                                    if ui.button("Remove Folder from Sidebar").clicked() {
                                        actions.push(Action::RemoveFolder(i));
                                        ui.close_menu();
                                    }
                                });
                        }
                    });
                }
            });
    }

    fn editor_area(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        egui::CentralPanel::default()
            .frame(egui::Frame::default().fill(EDITOR_BG))
            .show(ctx, |ui| {
                let Some(active) = self.active else {
                    ui.centered_and_justified(|ui| {
                        ui.label(
                            RichText::new("Add a folder (Ctrl+O) or create a new file (Ctrl+N)")
                                .color(GUTTER_FG),
                        );
                    });
                    return;
                };

                // Tabs
                egui::Frame::default().fill(TABS_BG).inner_margin(4.0).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    egui::ScrollArea::horizontal().show(ui, |ui| {
                        ui.horizontal(|ui| {
                            for (i, doc) in self.docs.iter().enumerate() {
                                let dirty = if doc.is_dirty() { " •" } else { "" };
                                let tab = ui
                                    .selectable_label(i == active, format!("{}{dirty}", doc.name()))
                                    .on_hover_text(
                                        doc.path.as_ref().map_or("untitled".into(), |p| p.display().to_string()),
                                    );
                                if tab.clicked() {
                                    actions.push(Action::Activate(i));
                                }
                                if tab.middle_clicked() || ui.small_button("×").clicked() {
                                    actions.push(Action::Close(i));
                                }
                                ui.add_space(6.0);
                            }
                        });
                    });
                });

                // Editor
                let doc = &mut self.docs[active];
                let editor_id = egui::Id::new(("editor", doc.id));
                if std::mem::take(&mut doc.fresh) {
                    let mut state = egui::TextEdit::load_state(ui.ctx(), editor_id).unwrap_or_default();
                    let start = egui::text::CCursorRange::one(egui::text::CCursor::new(0));
                    state.cursor.set_char_range(Some(start));
                    state.store(ui.ctx(), editor_id);
                }
                if std::mem::take(&mut self.focus_editor) {
                    ui.memory_mut(|m| m.request_focus(editor_id));
                }
                let font = FontId::monospace(FONT_SIZE);
                let syntaxes = &self.syntaxes;
                let fg = syntaxes.foreground();
                let first_line_before = first_line(&doc.text).to_owned();
                let scroll_id = ("scroll", doc.id);
                let Document { text, highlight: cache, language, .. } = &mut *doc;
                let colour = !language.is_plain() && text.len() <= highlight::MAX_BYTES;
                let language_name = language.name.clone();
                let mut layouter = |ui: &egui::Ui, text: &str, _wrap: f32| {
                    let job = if colour {
                        if !cache.update(syntaxes, &language_name, text, HIGHLIGHT_BUDGET) {
                            ui.ctx().request_repaint();
                        }
                        cache.layout(text, &font, fg)
                    } else {
                        LayoutJob::simple(text.to_owned(), font.clone(), fg, f32::INFINITY)
                    };
                    ui.fonts(|f| f.layout_job(job))
                };

                let mut cursor = None;
                egui::ScrollArea::both()
                    .id_salt(scroll_id)
                    .auto_shrink(false)
                    .show(ui, |ui| {
                        ui.horizontal_top(|ui| {
                            ui.add_space(6.0);
                            let lines = text.split('\n').count();
                            let width = lines.to_string().len();
                            let gutter: Vec<String> = (1..=lines).map(|n| format!("{n:>width$}")).collect();
                            ui.add(
                                egui::Label::new(
                                    RichText::new(gutter.join("\n")).font(font.clone()).color(GUTTER_FG),
                                )
                                .selectable(false),
                            );
                            let out = egui::TextEdit::multiline(text)
                                .id(editor_id)
                                .code_editor()
                                .frame(false)
                                .lock_focus(true)
                                .margin(egui::Margin::ZERO)
                                .desired_width(f32::INFINITY)
                                .min_size(ui.available_size())
                                .layouter(&mut layouter)
                                .show(ui);
                            cursor = out.cursor_range.map(|r| r.primary.ccursor.index);
                        });
                    });

                // Typing `<?php` or a shebang into a buffer with no known file name picks its language.
                if doc.language.source != Source::FileName && first_line(&doc.text) != first_line_before {
                    doc.language = syntaxes.detect(None, &doc.text);
                }
                if let Some(index) = cursor {
                    doc.set_cursor(index);
                }
            });
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        let Some(dialog) = self.dialog.take() else { return };
        let mut keep = true;
        let mut next: Option<Dialog> = None;

        match dialog {
            Dialog::OpenFolder { mut input, mut error } => {
                let mut submit = false;
                let modal = egui::Modal::new("open_folder".into()).show(ctx, |ui| {
                    ui.heading("Add Folder");
                    let r = ui.add(egui::TextEdit::singleline(&mut input).desired_width(420.0));
                    r.request_focus();
                    submit |= r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                    if let Some(e) = &error {
                        ui.colored_label(Color32::from_rgb(0xff, 0x90, 0x90), e);
                    }
                    ui.horizontal(|ui| {
                        submit |= ui.button("Add").clicked();
                        if ui.button("Cancel").clicked() {
                            keep = false;
                        }
                    });
                });
                if modal.should_close() {
                    keep = false;
                }
                if submit {
                    let path = expand(&input, &std::env::current_dir().unwrap_or_default());
                    if path.is_dir() {
                        self.add_folder(&path);
                        keep = false;
                    } else {
                        error = Some(format!("{} is not a folder", path.display()));
                    }
                }
                if keep {
                    next = Some(Dialog::OpenFolder { input, error });
                }
            }

            Dialog::SaveAs { doc_id, mut input, mut error, close_after } => {
                let Some(index) = self.index_of(doc_id) else { return };
                let mut submit = false;
                let modal = egui::Modal::new("save_as".into()).show(ctx, |ui| {
                    ui.heading(format!("Save {} as", self.docs[index].name()));
                    let r = ui.add(egui::TextEdit::singleline(&mut input).desired_width(420.0));
                    r.request_focus();
                    submit |= r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                    if let Some(e) = &error {
                        ui.colored_label(Color32::from_rgb(0xff, 0x90, 0x90), e);
                    }
                    ui.horizontal(|ui| {
                        submit |= ui.button("Save").clicked();
                        if ui.button("Cancel").clicked() {
                            keep = false;
                        }
                    });
                });
                if modal.should_close() {
                    keep = false;
                }
                if submit {
                    let path = expand(&input, &self.default_dir());
                    let is_own_file = self.docs[index].path.as_deref() == Some(path.as_path());
                    if path.is_dir() {
                        error = Some("That is a folder; add a file name".into());
                    } else if path.exists() && !is_own_file {
                        error = Some(format!("{} already exists", path.display()));
                    } else if self.docs.iter().any(|d| d.id != doc_id && d.path.as_deref() == Some(path.as_path())) {
                        error = Some("That file is open in another tab".into());
                    } else {
                        match self.docs[index].save_as(&path) {
                            Ok(()) => {
                                // A new name can mean a new language (untitled → notes.md).
                                let doc = &mut self.docs[index];
                                doc.language = self.syntaxes.detect(doc.path.as_deref(), &doc.text);
                                self.info(format!("Saved {}", path.display()));
                                self.refresh_roots(Some(&path));
                                if close_after {
                                    self.remove(index);
                                }
                                keep = false;
                            }
                            Err(e) => error = Some(format!("Can't save: {e}")),
                        }
                    }
                }
                if keep {
                    next = Some(Dialog::SaveAs { doc_id, input, error, close_after });
                }
            }

            Dialog::ConfirmClose { doc_id } => {
                let Some(index) = self.index_of(doc_id) else { return };
                let name = self.docs[index].name();
                let mut choice = None;
                let modal = egui::Modal::new("confirm_close".into()).show(ctx, |ui| {
                    ui.heading(format!("Save changes to {name}?"));
                    ui.label("Your changes will be lost if you don't save them.");
                    ui.horizontal(|ui| {
                        if ui.button("Save").clicked() {
                            choice = Some(0);
                        }
                        if ui.button("Don't Save").clicked() {
                            choice = Some(1);
                        }
                        if ui.button("Cancel").clicked() {
                            choice = Some(2);
                        }
                    });
                });
                match choice {
                    Some(0) => self.save(index, true),
                    Some(1) => self.remove(index),
                    Some(_) => {}
                    None if modal.should_close() => {}
                    None => next = Some(Dialog::ConfirmClose { doc_id }),
                }
            }

            Dialog::ConfirmQuit { error } => {
                let dirty: Vec<String> = self.docs.iter().filter(|d| d.is_dirty()).map(|d| d.name()).collect();
                let mut choice = None;
                let modal = egui::Modal::new("confirm_quit".into()).show(ctx, |ui| {
                    ui.heading("Quit with unsaved changes?");
                    ui.label(format!("Unsaved: {}", dirty.join(", ")));
                    if let Some(e) = &error {
                        ui.colored_label(Color32::from_rgb(0xff, 0x90, 0x90), e);
                    }
                    ui.horizontal(|ui| {
                        if ui.button("Save All").clicked() {
                            choice = Some(0);
                        }
                        if ui.button("Quit Without Saving").clicked() {
                            choice = Some(1);
                        }
                        if ui.button("Cancel").clicked() {
                            choice = Some(2);
                        }
                    });
                });
                match choice {
                    Some(0) => {
                        let mut failed = Vec::new();
                        for doc in self.docs.iter_mut().filter(|d| d.is_dirty()) {
                            if doc.save().is_err() {
                                failed.push(doc.name());
                            }
                        }
                        if failed.is_empty() {
                            self.allow_close = true;
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        } else {
                            let error = Some(format!(
                                "Not saved (untitled or write error): {}",
                                failed.join(", ")
                            ));
                            next = Some(Dialog::ConfirmQuit { error });
                        }
                    }
                    Some(1) => {
                        self.allow_close = true;
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    Some(_) => {}
                    None if modal.should_close() => {}
                    None => next = Some(Dialog::ConfirmQuit { error }),
                }
            }
        }

        // An action above may have opened a new dialog (e.g. Save → Save As).
        if self.dialog.is_none() {
            self.dialog = next;
        }
    }

    fn update_title(&mut self, ctx: &egui::Context) {
        let title = match self.active.map(|i| &self.docs[i]) {
            Some(doc) => format!("{}{} — Sup?!", doc.name(), if doc.is_dirty() { " ●" } else { "" }),
            None => "Sup?!".into(),
        };
        if title != self.title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.title = title;
        }
    }
}

impl eframe::App for Supreme {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.input(|i| i.viewport().close_requested())
            && !self.allow_close
            && self.docs.iter().any(Document::is_dirty)
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.dialog = Some(Dialog::ConfirmQuit { error: None });
        }

        if let Some((_, _, at)) = self.message {
            let left = MESSAGE_TTL.saturating_sub(at.elapsed());
            if left.is_zero() {
                self.message = None;
            } else {
                ctx.request_repaint_after(left);
            }
        }

        while let Ok(paths) = self.incoming.try_recv() {
            self.open_paths(&paths);
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }

        let mut actions = Vec::new();
        self.shortcuts(ctx, &mut actions);
        self.menu_bar(ctx, &mut actions);
        self.status_bar(ctx);
        self.sidebar(ctx, &mut actions);
        self.editor_area(ctx, &mut actions);
        for action in actions {
            self.apply(ctx, action);
        }
        self.dialogs(ctx);
        self.update_title(ctx);
    }
}

fn tree_node(ui: &mut egui::Ui, node: &mut Node, active: Option<&Path>, actions: &mut Vec<Action>) {
    if node.is_dir {
        egui::CollapsingHeader::new(&node.name)
            .id_salt(&node.path)
            .show(ui, |ui| {
                for child in node.children() {
                    tree_node(ui, child, active, actions);
                }
            });
    } else if ui
        .selectable_label(active == Some(node.path.as_path()), &node.name)
        .on_hover_text(node.path.display().to_string())
        .clicked()
    {
        actions.push(Action::OpenFile(node.path.clone()));
    }
}

fn first_line(text: &str) -> &str {
    text.split('\n').next().unwrap_or("")
}

/// Resolves `~` and relative paths typed into a dialog.
fn expand(input: &str, base: &Path) -> PathBuf {
    let input = input.trim();
    let path = match input.strip_prefix('~') {
        Some(rest) if rest.is_empty() || rest.starts_with('/') => {
            let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
            home.join(rest.trim_start_matches('/'))
        }
        _ => PathBuf::from(input),
    };
    if path.is_absolute() {
        path
    } else {
        base.join(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expand_paths() {
        let base = Path::new("/work");
        let home = PathBuf::from(std::env::var("HOME").unwrap());
        assert_eq!(expand("~", base), home);
        assert_eq!(expand("~/a.txt", base), home.join("a.txt"));
        assert_eq!(expand("b/c.rs", base), PathBuf::from("/work/b/c.rs"));
        assert_eq!(expand("  /abs  ", base), PathBuf::from("/abs"));
        assert_eq!(expand("~x", base), PathBuf::from("/work/~x"));
    }
}
